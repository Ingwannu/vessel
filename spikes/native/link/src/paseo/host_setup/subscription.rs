//! Bounded updates with the daemon's existing source-owned subscription lease.

use std::sync::Arc;

use serde::Deserialize;
use serde_json::{Value, json};
use tokio::{runtime::Handle, sync::broadcast};

use super::{PaseoClient, PaseoError, PaseoGeneration, SetupError, payload};
use crate::paseo::transport::PaseoEvent;

#[derive(Debug)]
pub(super) struct Events {
    client: PaseoClient,
    runtime: Handle,
    generation: PaseoGeneration,
    incoming: broadcast::Receiver<PaseoEvent>,
    subscription_id: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Receipt {
    subscription_id: String,
}

impl Events {
    pub(super) async fn open(
        client: PaseoClient,
        runtime: Handle,
        generation: PaseoGeneration,
        request: Value,
        response_kind: &str,
    ) -> Result<(Value, Self), SetupError> {
        let incoming = client.subscribe();
        let response = client
            .request_on(generation, request, response_kind)
            .await?;
        let Receipt { subscription_id } = payload(&response)?;
        if subscription_id.is_empty() {
            return Err(SetupError::Protocol);
        }
        Ok((
            response,
            Self {
                client,
                runtime,
                generation,
                incoming,
                subscription_id,
            },
        ))
    }

    pub(super) fn owns(&self, id: Option<&str>) -> bool {
        id == Some(self.subscription_id.as_str())
    }

    pub(super) async fn next(&mut self) -> Result<Arc<Value>, SetupError> {
        loop {
            match self.incoming.recv().await {
                Ok(PaseoEvent::Session {
                    generation,
                    message,
                }) if generation == self.generation => return Ok(message),
                Ok(PaseoEvent::Session { .. } | PaseoEvent::Binary { .. }) => {}
                Err(broadcast::error::RecvError::Lagged(_)) => {
                    return Err(PaseoError::EventLagged.into());
                }
                Err(broadcast::error::RecvError::Closed) => {
                    return Err(PaseoError::Disconnected.into());
                }
            }
        }
    }
}

impl Drop for Events {
    fn drop(&mut self) {
        let client = self.client.clone();
        let generation = self.generation;
        let subscription = std::mem::take(&mut self.subscription_id);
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
