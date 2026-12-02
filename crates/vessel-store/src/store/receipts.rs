//! Durable identified-prompt operations, always acknowledged after the writer commits.

use tokio::sync::oneshot;
use vessel_proto::timeline::{PromptDisposition, SubmissionAcceptedKind, SubmissionRefusal};
use vessel_proto::timeline::{PromptReceipt, SubmitPrompt, SubmitPromptReply};
use vessel_proto::{Creator, EventSeq};

use super::Store;
use crate::{
    ReceiptAdmission, ReceiptToken, StoreError,
    writer::{TimelineWrite, Write},
};

impl Store {
    /// Commit an actual actor-ticket target under its fresh owner's private token.
    /// Exact repeated targets are idempotent; settled targets cannot be replaced.
    /// The caller must first prove the target's canonical persistence watermark.
    ///
    /// # Errors
    /// A non-accepted/changed reservation, incompatible target, oversized state or
    /// failed transaction leaves the prior binding intact.
    pub async fn bind_prompt_receipt(
        &self,
        token: crate::ReceiptBindingToken,
        target: vessel_proto::timeline::PromptReceiptBinding,
    ) -> Result<(), StoreError> {
        let (done, committed) = oneshot::channel();
        self.send(Write::Timeline(TimelineWrite::Bind {
            token,
            target,
            done,
        }))
        .await?;
        committed.await.map_err(|_dropped| StoreError::Closed)?
    }

    /// Read the original retained outcome without reserving, dispatching or loading
    /// attachments. Session authorization and authenticated Creator come from the caller.
    /// Direct turn bindings remain unobserved until their actor fact is retained.
    ///
    /// # Errors
    /// A retained receipt cannot be decoded or the database cannot be read.
    pub async fn observe_prompt_receipt(
        &self,
        request: vessel_proto::timeline::ObservePromptReceipt,
        creator: Creator,
    ) -> Result<vessel_proto::timeline::ObservePromptReceiptReply, StoreError> {
        self.read(move |reader| {
            reader.with(|connection| {
                crate::timeline_admission::observation::observe_input(
                    connection,
                    &request.request,
                    &creator,
                )
            })
        })
        .await
    }

    /// Look up a retained outcome without reserving a fresh identity or dispatching.
    /// Replay remains available after a session stops, before live-provider preflight.
    ///
    /// # Errors
    /// A stored receipt cannot be decoded or the database cannot be read.
    pub async fn prompt_receipt(
        &self,
        request: SubmitPrompt,
        creator: Creator,
    ) -> Result<Option<SubmitPromptReply>, StoreError> {
        self.read(move |reader| {
            reader.with(|connection| {
                crate::timeline_admission::lookup_input(connection, &request, &creator)
            })
        })
        .await
    }

    /// Reserve replay protection before dispatch, or return an exact retained outcome.
    /// Provider-specific validation and authorization belong to the caller's preflight.
    ///
    /// # Errors
    /// Empty input, unknown session, corrupt accounting, or a failed store commit.
    pub async fn admit_prompt(
        &self,
        request: SubmitPrompt,
        creator: Creator,
    ) -> Result<ReceiptAdmission, StoreError> {
        let (done, committed) = oneshot::channel();
        self.send(Write::Timeline(TimelineWrite::Admit {
            request: Box::new(request),
            creator,
            done,
        }))
        .await?;
        committed.await.map_err(|_dropped| StoreError::Closed)?
    }

    /// Settle one fresh reservation only after provider/queue acceptance was observed.
    /// Dropping the token deliberately leaves an uncertain protected identity.
    ///
    /// # Errors
    /// The reservation disappeared/changed, its result exceeds the envelope, or commit failed.
    pub async fn accept_prompt(
        &self,
        token: ReceiptToken,
        accepted: SubmissionAcceptedKind,
    ) -> Result<PromptReceipt, StoreError> {
        self.accept_prompt_with_target(token, accepted, None).await
    }

    /// Commit the accepted direct start and its canonical turn binding together.
    /// The caller has already waited for the exact input echo's watermark.
    ///
    /// # Errors
    /// A changed reservation or failed binding/commit retains the pending receipt.
    pub async fn accept_started_prompt(
        &self,
        token: ReceiptToken,
        started: EventSeq,
    ) -> Result<PromptReceipt, StoreError> {
        self.accept_prompt_with_target(
            token,
            SubmissionAcceptedKind::Prompt {
                disposition: PromptDisposition::Started,
            },
            Some(vessel_proto::timeline::PromptReceiptBinding::Turn { started }),
        )
        .await
    }

    async fn accept_prompt_with_target(
        &self,
        token: ReceiptToken,
        accepted: SubmissionAcceptedKind,
        target: Option<vessel_proto::timeline::PromptReceiptBinding>,
    ) -> Result<PromptReceipt, StoreError> {
        let (done, committed) = oneshot::channel();
        self.send(Write::Timeline(TimelineWrite::Accept {
            token,
            accepted,
            target,
            done,
        }))
        .await?;
        committed.await.map_err(|_dropped| StoreError::Closed)?
    }
    /// Retain an exact actor-confirmed no-effect refusal under its existing reservation.
    /// It never releases replay protection or permits automatic redispatch.
    /// # Errors
    /// A changed reservation, oversized result or failed transaction refuses acknowledgement.
    pub async fn refuse_prompt(
        &self,
        token: ReceiptToken,
        reason: SubmissionRefusal,
    ) -> Result<SubmitPromptReply, StoreError> {
        let (done, committed) = oneshot::channel();
        self.send(Write::Timeline(TimelineWrite::Refuse {
            token,
            reason,
            done,
        }))
        .await?;
        committed.await.map_err(|_dropped| StoreError::Closed)?
    }
}
