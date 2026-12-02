//! Retained admission writes and acknowledgements, owned by the existing writer.

use super::apply::isolated;
use super::{Done, after};
use crate::StoreError;
use rusqlite::Transaction;
use std::sync::Arc;

pub(crate) enum TimelineWrite {
    Admit {
        request: Box<vessel_proto::timeline::SubmitPrompt>,
        creator: vessel_proto::Creator,
        done: Done<crate::ReceiptAdmission>,
    },
    Refuse {
        token: crate::ReceiptToken,
        reason: vessel_proto::timeline::SubmissionRefusal,
        done: Done<vessel_proto::timeline::SubmitPromptReply>,
    },
    Accept {
        token: crate::ReceiptToken,
        accepted: vessel_proto::timeline::SubmissionAcceptedKind,
        target: Option<vessel_proto::timeline::PromptReceiptBinding>,
        done: Done<vessel_proto::timeline::PromptReceipt>,
    },
    Bind {
        token: crate::ReceiptBindingToken,
        target: vessel_proto::timeline::PromptReceiptBinding,
        done: Done,
    },
}

impl std::fmt::Debug for TimelineWrite {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let kind = match self {
            Self::Admit { .. } => "Admit",
            Self::Refuse { .. } => "Refuse",
            Self::Accept { .. } => "Accept",
            Self::Bind { .. } => "Bind",
        };
        formatter.debug_struct(kind).finish_non_exhaustive()
    }
}

pub(super) enum TimelineAnswer {
    PromptAdmitted(
        Done<crate::ReceiptAdmission>,
        Result<crate::ReceiptAdmission, StoreError>,
    ),
    PromptRefused(
        Done<vessel_proto::timeline::SubmitPromptReply>,
        Result<vessel_proto::timeline::SubmitPromptReply, StoreError>,
    ),
    PromptAccepted(
        Done<vessel_proto::timeline::PromptReceipt>,
        Result<vessel_proto::timeline::PromptReceipt, StoreError>,
    ),
    Done(Done, Result<(), StoreError>),
}

impl TimelineAnswer {
    pub(super) fn send(self, failed: Option<&Arc<rusqlite::Error>>) -> bool {
        match self {
            Self::PromptAdmitted(done, result) => done.send(after(failed, result)).is_ok(),
            Self::PromptRefused(done, result) => done.send(after(failed, result)).is_ok(),
            Self::PromptAccepted(done, result) => done.send(after(failed, result)).is_ok(),
            Self::Done(done, result) => done.send(after(failed, result)).is_ok(),
        }
    }
}

pub(super) fn apply(transaction: &mut Transaction<'_>, write: TimelineWrite) -> TimelineAnswer {
    match write {
        TimelineWrite::Bind {
            token,
            target,
            done,
        } => TimelineAnswer::Done(
            done,
            isolated(transaction, |connection| {
                crate::timeline_admission::binding::record(connection, token, target)
            }),
        ),
        TimelineWrite::Admit {
            request,
            creator,
            done,
        } => TimelineAnswer::PromptAdmitted(
            done,
            isolated(transaction, |connection| {
                crate::timeline_admission::admit_input(connection, &request, &creator)
            }),
        ),
        TimelineWrite::Refuse {
            token,
            reason,
            done,
        } => TimelineAnswer::PromptRefused(
            done,
            isolated(transaction, |connection| {
                crate::timeline_admission::refuse_input(connection, token, reason)
            }),
        ),
        TimelineWrite::Accept {
            token,
            accepted,
            target,
            done,
        } => TimelineAnswer::PromptAccepted(
            done,
            isolated(transaction, |connection| {
                let binding = target.map(|target| (token.binding_token(), target));
                let receipt = crate::timeline_admission::accept_input(connection, token, accepted)?;
                if let Some((token, target)) = binding {
                    crate::timeline_admission::binding::record(connection, token, target)?;
                }
                Ok(receipt)
            }),
        ),
    }
}
