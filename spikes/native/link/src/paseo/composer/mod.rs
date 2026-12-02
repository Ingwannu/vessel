//! Paseo's composer wire boundary. The desktop keeps a prepared message intact
//! across uncertain replies because the daemon checks both its ID and payload.

mod attachment;
pub mod interaction;
mod upload;

use std::{fmt, num::TryFromIntError, sync::Arc};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::transport::{PaseoClient, PaseoError, PaseoGeneration};
use attachment::{Image, UploadedFile};

pub use attachment::{Attachment, AttachmentError, MAX_ATTACHMENT_BYTES, MAX_ATTACHMENTS};

/// An original Paseo agent ID, qualified by the authenticated client at dispatch.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct AgentId(Arc<str>);

impl AgentId {
    /// Keep the daemon's identifier verbatim, including non-UUID identifiers.
    #[must_use]
    pub fn new(id: impl Into<Arc<str>>) -> Self {
        Self(id.into())
    }
}

/// A prepared human prompt owns the exact body that the daemon will fingerprint.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Message {
    #[serde(rename = "type")]
    kind: RequestKind,
    agent_id: AgentId,
    #[serde(rename = "messageId")]
    id: MessageId,
    text: String,
    active_turn_behavior: ActiveTurnBehavior,
    images: Vec<Image>,
    attachments: Vec<UploadedFile>,
}

impl fmt::Debug for Message {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        // An operator may capture diagnostics without exporting the prompt
        // or its inline images, uploaded paths, or attachment names.
        formatter
            .debug_struct("Message")
            .field("image_count", &self.images.len())
            .field("file_count", &self.attachments.len())
            .finish_non_exhaustive()
    }
}

#[derive(Serialize)]
#[serde(transparent)]
struct MessageId(String);

#[derive(Serialize)]
enum RequestKind {
    #[serde(rename = "send_agent_message_request")]
    Send,
}

/// A queued local send uses steer to avoid interrupting a turn that wins
/// the race between the last ready event and the daemon receiving the message.
#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
enum ActiveTurnBehavior {
    Steer,
}

/// Daemon admission of the exact prompt. Content appears via the agent timeline.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Receipt {
    /// The daemon acknowledged an ordinary human send.
    Accepted,
    /// The daemon reported queue admission separately from eventual dispatch.
    Queued,
}

#[derive(Deserialize)]
struct Reply {
    payload: ReplyPayload,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ReplyPayload {
    agent_id: AgentId,
    accepted: bool,
    delivery_status: Option<QueuedStatus>,
    error: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum QueuedStatus {
    Queued,
}

/// Failures during attachment preparation or prompt admission.
#[derive(Debug, thiserror::Error)]
pub enum SendError {
    /// Transport lost or refused the operation.
    #[error(transparent)]
    Transport(#[from] PaseoError),
    /// A response or serialized request differed from the pinned protocol.
    #[error("Invalid composer message: {0}")]
    Codec(#[from] serde_json::Error),
    /// The request crossed an identity boundary in spite of transport correlation.
    #[error("The daemon replied for a different agent.")]
    WrongAgent,
    /// The daemon rejected a specific send request.
    #[error("{0}")]
    Refused(String),
    /// An attachment upload was refused or failed before the prompt was sent.
    #[error("{0}")]
    Upload(String),
    /// Retry the attachment preparation after a new connection has been admitted.
    #[error("Connection changed before attachment upload completed.")]
    UploadDisconnected,
    /// The upload receiver fell behind and could have missed its reply.
    #[error("Attachment upload response was lost.")]
    UploadResponseLost,
    /// The connection failed to finish an upload within the deadline.
    #[error("Attachment upload timed out.")]
    UploadTimeout(#[source] tokio::time::error::Elapsed),
    /// A bounded binary field could not be represented by Paseo's frame.
    #[error("Attachment metadata exceeds the wire limit.")]
    UploadFrameSize(#[source] TryFromIntError),
}

impl Message {
    /// Prepare attachments using the original connection, then mint one send ID.
    ///
    /// Ordinary files resolve to daemon-owned upload references and small
    /// supported images use Paseo's inline image representation. Callers can
    /// safely retain the resulting message for an exact retry.
    ///
    /// # Errors
    ///
    /// Returns a failure if any file cannot be uploaded on this generation.
    pub async fn prepare(
        client: &PaseoClient,
        generation: PaseoGeneration,
        agent_id: AgentId,
        text: String,
        files: &[Attachment],
    ) -> Result<Self, SendError> {
        let mut images = Vec::new();
        let mut attachments = Vec::new();
        for file in files {
            if let Some(image) = Image::inline(file) {
                images.push(image);
            } else {
                attachments.push(upload::upload(client, generation, file).await?);
            }
        }
        Ok(Self {
            kind: RequestKind::Send,
            agent_id,
            id: MessageId(Uuid::new_v4().to_string()),
            text,
            active_turn_behavior: ActiveTurnBehavior::Steer,
            images,
            attachments,
        })
    }

    /// Dispatch on the supplied generation of the same authenticated daemon.
    /// An explicit retry uses this same immutable body and message ID.
    ///
    /// # Errors
    ///
    /// Returns a daemon refusal or transport/codec failure. A transport error
    /// after transmission can leave the outcome uncertain.
    pub async fn deliver_on(
        &self,
        client: &PaseoClient,
        generation: PaseoGeneration,
    ) -> Result<Receipt, SendError> {
        let response = client
            .request_on(
                generation,
                serde_json::to_value(self)?,
                "send_agent_message_response",
            )
            .await?;
        self.receipt(serde_json::from_value::<Reply>(response)?.payload)
    }

    fn receipt(&self, reply: ReplyPayload) -> Result<Receipt, SendError> {
        if reply.agent_id != self.agent_id {
            return Err(SendError::WrongAgent);
        }
        if !reply.accepted {
            return Err(SendError::Refused(
                reply
                    .error
                    .unwrap_or_else(|| "The daemon refused the message.".to_owned()),
            ));
        }
        Ok(match reply.delivery_status {
            Some(QueuedStatus::Queued) => Receipt::Queued,
            None => Receipt::Accepted,
        })
    }
}

#[cfg(test)]
mod tests;
