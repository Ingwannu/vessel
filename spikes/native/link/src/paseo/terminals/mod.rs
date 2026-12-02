//! Typed Paseo terminal RPCs and slot ownership at the JSON/binary transport edge.

mod catalog;
mod stream;
mod wire;

pub use catalog::{
    CatalogChange, CatalogChanges, Profile, ProfileId, Script, ScriptAction, ScriptLifecycle,
    ScriptName,
};
pub use stream::{StreamEvent, TerminalStream};
pub use wire::{Terminal, TerminalId, Workspace};

use super::transport::{PaseoClient, PaseoError, PaseoEvent, PaseoGeneration};
use serde_json::json;

use wire::{Attached, Closed, Collection, Created, SubscriptionId, payload};

/// A terminal operation failure with remote message contents kept private.
#[derive(Debug, thiserror::Error)]
pub enum TerminalError {
    /// A request or send failed on the shared transport.
    #[error("terminal connection request failed")]
    Transport(#[from] PaseoError),
    /// The daemon's JSON did not satisfy the terminal schema.
    #[error("invalid terminal response")]
    Json(#[from] serde_json::Error),
    /// The daemon refused the operation.
    #[error("the daemon refused the terminal operation")]
    Refused,
    /// The daemon sent an invalid replay boundary.
    #[error("invalid terminal replay")]
    Replay,
    /// The receiver missed frames and requires a new snapshot.
    #[error("terminal stream fell behind")]
    Lagged,
    /// The stream's generation ended.
    #[error("terminal stream disconnected")]
    Disconnected,
}

/// How much history to recover after attaching.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Restore {
    /// Restore the retained terminal history.
    Full,
    /// Recover a shorter snapshot after the receiver fell behind.
    Visible,
}

/// Operations pinned to the authenticated generation that owns the terminal slots.
#[derive(Clone)]
pub struct Terminals {
    client: PaseoClient,
    generation: PaseoGeneration,
}

impl std::fmt::Debug for Terminals {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Terminals").finish_non_exhaustive()
    }
}

impl Terminals {
    /// Pin requests and sends to a session which owns their subscriptions.
    #[must_use]
    pub const fn new(client: PaseoClient, generation: PaseoGeneration) -> Self {
        Self { client, generation }
    }

    /// Subscribe to workspace terminal metadata. The returned list is its initial snapshot.
    ///
    /// # Errors
    ///
    /// Returns a transport or protocol error when the list cannot be observed.
    pub async fn observe(&self, workspace: Workspace) -> Result<TerminalList, TerminalError> {
        let events = self.client.subscribe();
        let response = self
            .client
            .request_on(
                self.generation,
                json!({
                    "type": "subscribe_terminals_request",
                    "workspaceId": workspace.id(),
                    "cwd": workspace.cwd(),
                }),
                "terminals_changed",
            )
            .await?;
        let snapshot: Collection = payload(response)?;
        Ok(TerminalList {
            terminals: self.clone(),
            workspace,
            subscription: snapshot.subscription_id,
            initial: snapshot.terminals,
            events,
        })
    }

    /// Start a shell in the daemon's selected workspace.
    ///
    /// # Errors
    ///
    /// Returns an error on refusal, disconnect, or a malformed receipt.
    pub async fn create(&self, workspace: &Workspace) -> Result<Terminal, TerminalError> {
        self.create_request(json!({
            "type": "create_terminal_request",
            "workspaceId": workspace.id(),
            "cwd": workspace.cwd(),
        }))
        .await
    }

    async fn create_request(&self, message: serde_json::Value) -> Result<Terminal, TerminalError> {
        let response = self
            .client
            .request_on(self.generation, message, "create_terminal_response")
            .await?;
        let created: Created = payload(response)?;
        created.terminal.ok_or(TerminalError::Refused)
    }

    /// Kill a shell after an explicit close in the view.
    ///
    /// # Errors
    ///
    /// Returns an error when the daemon did not confirm the close.
    pub async fn close(&self, terminal: &TerminalId) -> Result<(), TerminalError> {
        let response = self
            .client
            .request_on(
                self.generation,
                json!({"type": "kill_terminal_request", "terminalId": terminal}),
                "kill_terminal_response",
            )
            .await?;
        let closed: Closed = payload(response)?;
        if closed.success && &closed.terminal_id == terminal {
            Ok(())
        } else {
            Err(TerminalError::Refused)
        }
    }

    /// Attach to a shell and start reading its ANSI history followed by live output.
    ///
    /// # Errors
    ///
    /// Returns an error if the shell is gone, the slot cannot be acquired, or the feed lags.
    pub async fn attach(
        &self,
        terminal: TerminalId,
        restore: Restore,
    ) -> Result<TerminalStream, TerminalError> {
        let mut events = self.client.subscribe();
        let restore = match restore {
            Restore::Full => "full-snapshot",
            Restore::Visible => "visible-snapshot",
        };
        let response = self
            .client
            .request_on(
                self.generation,
                json!({
                    "type": "subscribe_terminal_request",
                    "terminalId": terminal,
                    "restore": {"mode": restore},
                }),
                "subscribe_terminal_response",
            )
            .await?;
        let attached: Attached = payload(response)?;
        let slot = attached
            .slot
            .filter(|_| attached.error.is_none())
            .ok_or(TerminalError::Refused)?;
        // The request can resolve before the subscriber has consumed older messages.
        // Walk up to this receipt before trusting any binary frame on the returned slot.
        let receipt = stream::skip_to_receipt(&mut events, self.generation, &attached.request_id);
        if receipt.is_err() || attached.terminal_id != terminal {
            self.detach(&terminal, attached.subscription_id.as_ref())
                .await;
            receipt?;
            return Err(TerminalError::Refused);
        }
        Ok(TerminalStream::new(
            self.clone(),
            terminal,
            slot,
            attached.subscription_id,
            events,
        ))
    }

    async fn detach(&self, terminal: &TerminalId, subscription: Option<&SubscriptionId>) {
        if let Some(subscription) = subscription {
            self.release(subscription).await;
        } else {
            let _released = self
                .client
                .send_on(
                    self.generation,
                    json!({
                        "type": "unsubscribe_terminal_request", "terminalId": terminal,
                    }),
                )
                .await;
        }
    }

    async fn release(&self, subscription: &SubscriptionId) {
        drop(
            self.client
                .request_on(
                    self.generation,
                    json!({"type": "subscription.release.request", "subscriptionId": subscription}),
                    "subscription.release.response",
                )
                .await,
        );
    }
}

/// A workspace-scoped terminal list. Dispose it when leaving the workspace.
#[derive(Debug)]
pub struct TerminalList {
    terminals: Terminals,
    workspace: Workspace,
    subscription: Option<SubscriptionId>,
    initial: Vec<Terminal>,
    events: tokio::sync::broadcast::Receiver<PaseoEvent>,
}

impl TerminalList {
    /// Move out the initial snapshot.
    #[must_use]
    pub fn take_initial(&mut self) -> Vec<Terminal> {
        std::mem::take(&mut self.initial)
    }

    /// Read the next complete collection from the daemon.
    ///
    /// # Errors
    ///
    /// Returns an error when the receiver disconnects, lags, or receives a malformed list.
    pub async fn next(&mut self) -> Result<Vec<Terminal>, TerminalError> {
        loop {
            let event = self
                .events
                .recv()
                .await
                .map_err(|error| stream::receive_error(&error))?;
            let PaseoEvent::Session {
                generation,
                message,
            } = event
            else {
                continue;
            };
            if generation != self.terminals.generation
                || message.get("type").and_then(serde_json::Value::as_str)
                    != Some("terminals_changed")
            {
                continue;
            }
            let collection: Collection = wire::borrow_payload(&message)?;
            if collection.request_id.is_none() && self.matches(&collection) {
                return Ok(collection.terminals);
            }
        }
    }

    fn matches(&self, collection: &Collection) -> bool {
        if let Some(subscription) = &self.subscription {
            collection.subscription_id.as_ref() == Some(subscription)
        } else {
            collection.workspace_id.as_deref() == Some(self.workspace.id())
                && collection.cwd.as_deref() == Some(self.workspace.cwd())
        }
    }

    /// Release the daemon's collection observation on its original connection.
    pub async fn release(self) {
        if let Some(subscription) = self.subscription {
            self.terminals.release(&subscription).await;
        } else {
            let _released = self
                .terminals
                .client
                .send_on(
                    self.terminals.generation,
                    json!({
                        "type": "unsubscribe_terminals_request",
                        "workspaceId": self.workspace.id(), "cwd": self.workspace.cwd(),
                    }),
                )
                .await;
        }
    }
}
