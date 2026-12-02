//! Paseo owned live event subscription, scoped to its authenticated connection.
//! Notification previews are display data and must stay out of diagnostics.

use serde::Deserialize;
use serde_json::{Value, json};
use tokio::{runtime::Handle, sync::broadcast};
use vessel_app_view::prefs::NoticePlugin;

use super::{
    super::transport::{PaseoClient, PaseoConnection, PaseoError, PaseoEvent, PaseoGeneration},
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
    /// Which source can open a conversation on this exact authenticated host.
    pub agent: Option<NoticeAgent>,
    /// Plugin preference key, independent of its title or open target.
    pub plugin: Option<NoticePlugin>,
    /// Whether this client won the daemon's delivery election.
    pub delivery: Delivery,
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

/// An agent identifier delivered by the authenticated daemon.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoticeAgent(String);

impl NoticeAgent {
    /// Exact daemon agent ID for the desktop activation resolver.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Parse an exact agent ID without rewriting whitespace or control characters.
    #[must_use]
    pub fn checked(value: String) -> Option<Self> {
        (!value.is_empty()
            && value.len() <= 2048
            && value.trim() == value
            && !value.chars().any(char::is_control))
        .then_some(Self(value))
    }
}

/// Owned feed mode determines whether the daemon may elect this desktop.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Delivery {
    /// A view-only live notification.
    #[default]
    Passive,
    /// The elected local delivery or eligibility for that election.
    Elected,
}

/// Category eligibility, which can be more restrictive than the live feed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Claims {
    /// Agent attention.
    pub agents: Delivery,
    /// Terminal attention.
    pub terminals: Delivery,
    /// Plugin notifications, if supported by the daemon.
    pub plugins: Delivery,
}

impl Claims {
    /// Whether the desktop should publish presence for delivery election.
    #[must_use]
    pub const fn participates(self) -> bool {
        matches!(self.agents, Delivery::Elected)
            || matches!(self.terminals, Delivery::Elected)
            || matches!(self.plugins, Delivery::Elected)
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
    Plugin(Plugin),
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Agent {
    #[serde(rename = "agentId")]
    id: String,
    reason: AgentReason,
    timestamp: String,
    should_notify: bool,
    notification: Option<AgentPreview>,
}

#[derive(Deserialize)]
struct AgentPreview {
    #[serde(flatten)]
    preview: Preview,
    data: AgentData,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AgentData {
    server_id: String,
    agent_id: String,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
enum AgentReason {
    Finished,
    Error,
    Permission,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Terminal {
    reason: TerminalReason,
    should_notify: bool,
    #[serde(flatten)]
    preview: Preview,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Plugin {
    #[serde(rename = "pluginId")]
    id: String,
    server_id: Option<String>,
    should_notify: bool,
    open: Option<PluginOpen>,
    #[serde(flatten)]
    preview: Preview,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum PluginOpen {
    Agent {
        #[serde(rename = "agentId")]
        agent_id: String,
    },
    #[serde(other)]
    Other,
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
    host: String,
    subscriptions: Vec<SubscriptionId>,
    incoming: broadcast::Receiver<PaseoEvent>,
}

impl std::fmt::Debug for Feed {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Feed").finish_non_exhaustive()
    }
}

impl Feed {
    /// Register all live categories and claim only the enabled categories.
    ///
    /// # Errors
    ///
    /// Returns transport refusal or a malformed subscription receipt.
    pub async fn open(
        client: PaseoClient,
        runtime: Handle,
        generation: PaseoGeneration,
        topics: NoticeTopics,
        claims: Claims,
    ) -> Result<Self, NoticesError> {
        let host = match &*client.connection().borrow() {
            PaseoConnection::Connected {
                generation: current,
                server,
            } if *current == generation => server.server_id.clone(),
            PaseoConnection::Connecting
            | PaseoConnection::Connected { .. }
            | PaseoConnection::Disconnected { .. } => {
                return Err(PaseoError::StaleGeneration.into());
            }
        };
        let incoming = client.subscribe();
        let mut feed = Self {
            client,
            runtime,
            generation,
            host,
            subscriptions: Vec::new(),
            incoming,
        };
        let mut categories = vec![
            ("agent_attention_required", claims.agents),
            ("terminal_attention_required", claims.terminals),
        ];
        if matches!(topics, NoticeTopics::CoreAndPlugins) {
            categories.push(("plugin.notification", claims.plugins));
        }
        for delivery in [Delivery::Passive, Delivery::Elected] {
            let events: Vec<_> = categories
                .iter()
                .filter_map(|(event, mode)| (*mode == delivery).then_some(*event))
                .collect();
            if !events.is_empty() {
                feed.subscribe_group(events, delivery).await?;
            }
        }
        Ok(feed)
    }

    async fn subscribe_group(
        &mut self,
        events: Vec<&'static str>,
        delivery: Delivery,
    ) -> Result<(), NoticesError> {
        let receipt = self
            .client
            .request_on(
                self.generation,
                json!({
                    "type":"session.events.set_subscription.request",
                    "events":events,
                    "notifications": delivery == Delivery::Elected
                }),
                "session.events.set_subscription.response",
            )
            .await?;
        let response: SubscriptionResponse = serde_json::from_value(receipt)?;
        self.subscriptions.push(response.payload.subscription_id);
        Ok(())
    }

    /// Release the old election slots before re-adding changed settings.
    pub async fn release(mut self) {
        while let Some(subscription) = self.subscriptions.last() {
            release(&self.client, self.generation, subscription).await;
            let _released = self.subscriptions.pop();
        }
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
                    if let Some(attention) = decode(&message, &self.subscriptions, &self.host)? {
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
        for subscription in std::mem::take(&mut self.subscriptions) {
            let client = self.client.clone();
            let generation = self.generation;
            // Retirement may leave the old host connection usable elsewhere.
            drop(
                self.runtime
                    .spawn(async move { release(&client, generation, &subscription).await }),
            );
        }
    }
}

async fn release(client: &PaseoClient, generation: PaseoGeneration, subscription: &SubscriptionId) {
    let _released = client
        .request_on(
            generation,
            json!({"type":"subscription.release.request", "subscriptionId": subscription.0}),
            "subscription.release.response",
        )
        .await;
}

fn decode(
    value: &Value,
    subscriptions: &[SubscriptionId],
    host: &str,
) -> Result<Option<Attention>, NoticesError> {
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
    if !subscriptions
        .iter()
        .any(|subscription| id == subscription.0)
    {
        return Ok(None);
    }
    let event: Event = Event::deserialize(value)?;
    Ok(Some(event.into_attention(host)))
}

impl Event {
    fn into_attention(self, host: &str) -> Attention {
        match self {
            Self::Agent(event) => event.into_attention(host),
            Self::Terminal(event) => {
                let kind = match event.reason {
                    TerminalReason::Finished => AttentionKind::TerminalFinished,
                    TerminalReason::NeedsInput => AttentionKind::TerminalInput,
                };
                Attention::new(
                    kind,
                    Some(event.preview),
                    event.should_notify,
                    None,
                    None,
                    None,
                )
            }
            Self::Plugin(event) => event.into_attention(host),
        }
    }
}

impl Agent {
    fn into_attention(self, host: &str) -> Attention {
        let kind = match self.reason {
            AgentReason::Finished => AttentionKind::AgentFinished,
            AgentReason::Error => AttentionKind::AgentError,
            AgentReason::Permission => AttentionKind::AgentPermission,
        };
        let at = chrono::DateTime::parse_from_rfc3339(&self.timestamp)
            .ok()
            .map(|at| at.to_utc());
        // The envelope's agent and authenticated server are authoritative.
        // A contradictory preview must never become a different click target.
        let consistent = self.notification.as_ref().is_none_or(|preview| {
            preview.data.server_id == host && preview.data.agent_id == self.id
        });
        let routed = consistent.then(|| NoticeAgent::checked(self.id)).flatten();
        Attention::new(
            kind,
            self.notification.map(|payload| payload.preview),
            self.should_notify && consistent,
            at,
            routed,
            None,
        )
    }
}

impl Plugin {
    fn into_attention(self, host: &str) -> Attention {
        let consistent = self.server_id.as_deref().is_none_or(|peer| peer == host);
        let routed = match self.open {
            Some(PluginOpen::Agent { agent_id }) if consistent => NoticeAgent::checked(agent_id),
            Some(PluginOpen::Agent { .. } | PluginOpen::Other) | None => None,
        };
        Attention::new(
            AttentionKind::Plugin,
            Some(self.preview),
            self.should_notify && consistent,
            None,
            routed,
            NoticePlugin::try_from(self.id).ok(),
        )
    }
}

impl Attention {
    fn new(
        kind: AttentionKind,
        preview: Option<Preview>,
        should_notify: bool,
        occurred_at: Option<chrono::DateTime<chrono::Utc>>,
        agent: Option<NoticeAgent>,
        plugin: Option<NoticePlugin>,
    ) -> Self {
        let (title, body) =
            preview.map_or((None, None), |copy| (Some(copy.title), Some(copy.body)));
        let delivery = if should_notify {
            Delivery::Elected
        } else {
            Delivery::Passive
        };
        Self {
            title,
            body,
            kind,
            occurred_at,
            agent,
            plugin,
            delivery,
        }
    }
}

#[cfg(test)]
mod tests;
