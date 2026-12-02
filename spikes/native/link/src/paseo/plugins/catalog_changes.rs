//! Passive invalidation for the installed list and live contribution catalog.

use serde::Deserialize;
use serde_json::{Value, json};
use tokio::{runtime::Handle, sync::broadcast};

use super::super::transport::{PaseoClient, PaseoEvent, PaseoGeneration};
use super::{PluginError, wire::payload};

/// An owned catalog observer for one authenticated generation.
pub struct CatalogChanges {
    client: PaseoClient,
    runtime: Handle,
    generation: PaseoGeneration,
    subscription: String,
    events: broadcast::Receiver<PaseoEvent>,
}

impl std::fmt::Debug for CatalogChanges {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("CatalogChanges")
            .field("generation", &self.generation)
            .finish_non_exhaustive()
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Subscription {
    subscription_id: String,
}

impl CatalogChanges {
    /// Observe publications independently of plugin configuration replies.
    ///
    /// # Errors
    /// Returns transport refusal or an invalid subscription receipt.
    pub async fn open(
        client: PaseoClient,
        runtime: Handle,
        generation: PaseoGeneration,
    ) -> Result<Self, PluginError> {
        // Listen before registration so a publication racing the receipt is retained.
        let events = client.subscribe();
        let response = client
            .request_on(
                generation,
                json!({
                    "type": "session.events.set_subscription.request",
                    "events": ["status.plugin_catalog_changed"],
                    "notifications": false,
                }),
                "session.events.set_subscription.response",
            )
            .await?;
        let receipt: Subscription = payload(response)?;
        Ok(Self {
            client,
            runtime,
            generation,
            subscription: receipt.subscription_id,
            events,
        })
    }

    /// Wait for a new snapshot to be needed. Lag requires the same reread.
    /// Returns false when the event channel closes.
    pub async fn changed(&mut self) -> bool {
        loop {
            match self.events.recv().await {
                // The v1 status push has no subscription ID, so scope it by generation.
                Ok(PaseoEvent::Session {
                    generation,
                    message,
                }) if generation == self.generation && is_catalog_change(&message) => {
                    return true;
                }
                Ok(_) => {}
                Err(broadcast::error::RecvError::Lagged(_)) => return true,
                Err(broadcast::error::RecvError::Closed) => return false,
            }
        }
    }
}

impl Drop for CatalogChanges {
    fn drop(&mut self) {
        let client = self.client.clone();
        let generation = self.generation;
        let subscription = std::mem::take(&mut self.subscription);
        drop(self.runtime.spawn(async move {
            let _released = client
                .request_on(
                    generation,
                    json!({"type": "subscription.release.request", "subscriptionId": subscription}),
                    "subscription.release.response",
                )
                .await;
        }));
    }
}

fn is_catalog_change(message: &Value) -> bool {
    message.get("type").and_then(Value::as_str) == Some("status")
        && message.pointer("/payload/status").and_then(Value::as_str)
            == Some("plugin_catalog_changed")
}
