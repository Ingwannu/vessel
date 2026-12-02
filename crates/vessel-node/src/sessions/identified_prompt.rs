//! Dispatch only a fresh committed receipt reservation. A lost client reply
//! leaves the original owner running to its durable acceptance, within the
//! node's normal task tracker.

use std::{sync::Arc, time::Duration};

use vessel_agent::InputError;
use vessel_proto::timeline::{
    SubmissionDelivery, SubmissionRefusal, SubmitPrompt, SubmitPromptReply,
};
use vessel_proto::{Creator, Delivered, SessionMode};
use vessel_session::SessionError;
use vessel_store::ReceiptAdmission;

use super::{Found, Sessions};
use crate::{error::ServiceError, persist, recovery::Operation};

const RECEIPT_DEADLINE: Duration = Duration::from_secs(30);

impl Sessions {
    pub(crate) async fn submit_identified_prompt(
        self: &Arc<Self>,
        request: SubmitPrompt,
        by: Creator,
        operation: Option<Arc<Operation>>,
    ) -> Result<SubmitPromptReply, ServiceError> {
        let sessions = Arc::clone(self);
        self.tasks
            .spawn(async move {
                let _owned = operation;
                sessions.admit_identified_prompt(request, by).await
            })
            .await
            .map_err(ServiceError::Task)?
    }

    async fn admit_identified_prompt(
        &self,
        request: SubmitPrompt,
        by: Creator,
    ) -> Result<SubmitPromptReply, ServiceError> {
        let found = self.find(request.session).await?;
        // Replays still work after the session ends or upload references expire.
        // The stored fingerprint uses the original request, not resolved metadata.
        if let Some(reply) = self
            .store
            .prompt_receipt(request.clone(), by.clone())
            .await?
        {
            return Ok(reply);
        }
        let Found::Live {
            handle,
            mut durability,
        } = found
        else {
            return Ok(not_admitted(request, SubmissionRefusal::SessionEnded));
        };
        // Direct Starts have an exact committed driver echo today. The other
        // delivery modes need their own durable queue or cancellation owner.
        if !matches!(handle.info().spec.mode, SessionMode::Structured { .. })
            || request.delivery != SubmissionDelivery::Start
            || request.native_command.is_some()
            || request.content.is_empty()
        {
            return Ok(not_admitted(request, SubmissionRefusal::InvalidContent));
        }
        let content = self.attached(&handle, request.content.clone()).await?;
        let message = request.message.clone();
        let session = request.session;
        let token = match self.store.admit_prompt(request, by.clone()).await? {
            ReceiptAdmission::New(token) => token,
            ReceiptAdmission::Existing(reply) => return Ok(reply),
        };

        let (delivered, turn) = match handle.prompt_identified(content, by, message.clone()).await {
            Ok(result) => result,
            Err(error) => {
                if let Some(refusal) = no_effect(&error)
                    && let Ok(reply) = self.store.refuse_prompt(token, refusal).await
                {
                    return Ok(reply);
                }
                return Ok(SubmitPromptReply::OutcomeUnknown { message });
            }
        };
        if delivered == Delivered::Started
            && let Ok(Ok(started)) = tokio::time::timeout(RECEIPT_DEADLINE, turn).await
            && let Some(through) = started.next()
            && matches!(
                tokio::time::timeout(
                    RECEIPT_DEADLINE,
                    persist::wait_until(session, &mut durability, through)
                )
                .await,
                Ok(Ok(()))
            )
            && let Ok(receipt) = self.store.accept_started_prompt(token, started).await
        {
            return Ok(SubmitPromptReply::Accepted { receipt });
        }
        Ok(SubmitPromptReply::OutcomeUnknown { message })
    }
}

fn not_admitted(request: SubmitPrompt, reason: SubmissionRefusal) -> SubmitPromptReply {
    SubmitPromptReply::NotAdmitted {
        message: request.message,
        reason,
    }
}

fn no_effect(error: &SessionError) -> Option<SubmissionRefusal> {
    // These refusals are produced before the driver can dispatch input.
    if let SessionError::Moving = error {
        return Some(SubmissionRefusal::Moving);
    }
    if let SessionError::Attachment(_) = error {
        return Some(SubmissionRefusal::AttachmentsUnavailable);
    }
    if let SessionError::Input(InputError::TurnInProgress) = error {
        return Some(SubmissionRefusal::TurnRunning);
    }
    None
}
