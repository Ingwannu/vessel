//! Paseo owned live event subscription, scoped to its authenticated connection.
//! Notification previews are display data and must stay out of diagnostics.

use serde::Deserialize;
use serde_json::{Value, json};
use tokio::{runtime::Handle, sync::broadcast};

use super::{
    super::transport::{PaseoClient, PaseoEvent, PaseoGeneration},
    NoticesError,
};

/// The subscription ID is assigned by the daemon and valid for one connection.
#[derive(Debug, PartialEq, Eq, Deserialize)]
#[serde(transparent)]
struct SubscriptionId(String);

/// One live event, decoded without opaque plugin data or actions.
pub struct Attention {
    /// The daemon's user-facing title, when it supplies one.
    pub title: Option<String>,
    /// The daemon's user-facing preview, when it supplies one.
    pub body: Option<String>,
    /// The category when the daemon sends only an agent attention signal.
    pub kind: AttentionKind,
    /// The UTC event timestamp, if the message has one.
    pub occurred_at: Option<chrono::DateTime<chrono::Utc>>,
}

impl std::fmt::Debug for Attention {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Attention")
            .field("kind", &self.kind)
            .field("occurred_at", &self.occurred_at)
            .finish_non_exhaustive()
    }
}

/// Local copy can describe an event even when the daemon omits its preview.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttentionKind {
    /// Agent turn finished.
    AgentFinished,
    /// Agent needs user consent.
    AgentPermission,
    /// Agent reported a failure.
    AgentError,
    /// Terminal reported process completion.
    TerminalFinished,
    /// Terminal needs user input.
    TerminalInput,
    /// A daemon plugin published an alert.
    Plugin,
}

/// Select which notification categories are advertised by this daemon.
#[derive(Debug, Clone, Copy)]
pub enum NoticeTopics {
    /// Agent and terminal attention.
    Core,
    /// Core events plus plugin notifications.
    CoreAndPlugins,
}

#[derive(Deserialize)]
#[serde(tag = "type", content = "payload")]
enum Event {
    #[serde(rename = "agent_attention_required")]
    Agent(Agent),
    #[serde(rename = "terminal_attention_required")]
    Terminal(Terminal),
    #[serde(rename = "plugin.notification")]
    Plugin(Preview),
}

#[derive(Deserialize)]
struct Agent {
    reason: AgentReason,
    timestamp: String,
    notification: Option<Preview>,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
enum AgentReason {
    Finished,
    Error,
    Permission,
}

#[derive(Deserialize)]
struct Terminal {
    reason: TerminalReason,
    #[serde(flatten)]
    preview: Preview,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
enum TerminalReason {
    Finished,
    NeedsInput,
}

#[derive(Deserialize)]
struct Preview {
    title: String,
    body: String,
}

#[derive(Deserialize)]
struct SubscriptionResponse {
    payload: Subscription,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Subscription {
    subscription_id: SubscriptionId,
}

/// Bounded receiver tied to one daemon-owned event subscription.
pub struct Feed {
    client: PaseoClient,
    runtime: Handle,
    generation: PaseoGeneration,
    subscription: SubscriptionId,
    incoming: broadcast::Receiver<PaseoEvent>,
}

impl std::fmt::Debug for Feed {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Feed").finish_non_exhaustive()
    }
}

impl Feed {
    /// Register a live view without claiming operating-system alert delivery.
    /// The existing push recipients keep their delivery rights.
    ///
    /// # Errors
    ///
    /// Returns transport refusal or a malformed subscription receipt.
    pub async fn open(
        client: PaseoClient,
        runtime: Handle,
        generation: PaseoGeneration,
        topics: NoticeTopics,
    ) -> Result<Self, NoticesError> {
        let incoming = client.subscribe();
        let mut events = vec!["agent_attention_required", "terminal_attention_required"];
        if matches!(topics, NoticeTopics::CoreAndPlugins) {
            events.push("plugin.notification");
        }
        let receipt = client
            .request_on(
                generation,
                json!({
                    "type":"session.events.set_subscription.request",
                    "events":events,
                    "notifications":false
                }),
                "session.events.set_subscription.response",
            )
            .await?;
        let response: SubscriptionResponse = serde_json::from_value(receipt)?;
        Ok(Self {
            client,
            runtime,
            generation,
            subscription: response.payload.subscription_id,
            incoming,
        })
    }

    /// Wait for the next event from this generation and subscription.
    ///
    /// # Errors
    ///
    /// Reports broadcast lag (the caller can resume from the next available
    /// event), connection shutdown, or an invalid payload for this subscription.
    pub async fn next_event(&mut self) -> Result<Attention, NoticesError> {
        loop {
            match self.incoming.recv().await {
                Ok(PaseoEvent::Session {
                    generation,
                    message,
                }) if generation == self.generation => {
                    if let Some(attention) = decode(&message, &self.subscription)? {
                        return Ok(attention);
                    }
                }
                Ok(_) => {}
                Err(broadcast::error::RecvError::Lagged(_)) => {
                    return Err(NoticesError::FeedLagged);
                }
                Err(broadcast::error::RecvError::Closed) => return Err(NoticesError::FeedClosed),
            }
        }
    }
}

impl Drop for Feed {
    fn drop(&mut self) {
        let client = self.client.clone();
        let generation = self.generation;
        let message = json!({
            "type":"subscription.release.request",
            "subscriptionId": self.subscription.0
        });
        // A host switch can leave the old connection usable elsewhere. Release
        // its slot even when the GPUI entity that owned it has already gone.
        drop(self.runtime.spawn(async move {
            let _released = client
                .request_on(generation, message, "subscription.release.response")
                .await;
        }));
    }
}

fn decode(value: &Value, subscription: &SubscriptionId) -> Result<Option<Attention>, NoticesError> {
    if !matches!(
        value.get("type").and_then(Value::as_str),
        Some("agent_attention_required" | "terminal_attention_required" | "plugin.notification")
    ) {
        return Ok(None);
    }
    let Some(id) = value
        .pointer("/payload/subscriptionId")
        .and_then(Value::as_str)
    else {
        return Ok(None);
    };
    if id != subscription.0 {
        return Ok(None);
    }
    let event: Event = Event::deserialize(value)?;
    Ok(Some(event.into_attention()))
}

impl Event {
    fn into_attention(self) -> Attention {
        let (kind, copy, occurred_at) = match self {
            Self::Agent(event) => {
                let kind = match event.reason {
                    AgentReason::Finished => AttentionKind::AgentFinished,
                    AgentReason::Error => AttentionKind::AgentError,
                    AgentReason::Permission => AttentionKind::AgentPermission,
                };
                let at = chrono::DateTime::parse_from_rfc3339(&event.timestamp)
                    .ok()
                    .map(|at| at.to_utc());
                (kind, event.notification, at)
            }
            Self::Terminal(event) => {
                let kind = match event.reason {
                    TerminalReason::Finished => AttentionKind::TerminalFinished,
                    TerminalReason::NeedsInput => AttentionKind::TerminalInput,
                };
                (kind, Some(event.preview), None)
            }
            Self::Plugin(event) => (AttentionKind::Plugin, Some(event), None),
        };
        let (title, body) = copy.map_or((None, None), |copy| (Some(copy.title), Some(copy.body)));
        Attention {
            title,
            body,
            kind,
            occurred_at,
        }
    }
}

#[cfg(test)]
mod tests;
