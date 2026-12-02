//! Bounded actor messages and caller-owned reply channels.

use std::time::Duration;

use serde_json::Value;
use tokio::sync::oneshot;

use super::wire::Frame;
use super::{PaseoError, PaseoGeneration};

pub(super) struct Command {
    pub(super) generation: PaseoGeneration,
    pub(super) frame: Frame,
    pub(super) answer: Answer,
    pub(super) budget: tokio::sync::OwnedSemaphorePermit,
}

pub(super) struct Cleanup {
    pub(super) generation: PaseoGeneration,
    pub(super) frame: Frame,
}

pub(super) enum Answer {
    Sent(oneshot::Sender<Result<(), PaseoError>>),
    Reply {
        request_id: String,
        response_type: String,
        timeout: Duration,
        reply: oneshot::Sender<Result<Value, PaseoError>>,
    },
}

impl Answer {
    pub(super) fn is_closed(&self) -> bool {
        match self {
            Self::Sent(reply) => reply.is_closed(),
            Self::Reply { reply, .. } => reply.is_closed(),
        }
    }

    pub(super) fn fail(self, error: PaseoError) {
        match self {
            Self::Sent(reply) => {
                let _result = reply.send(Err(error));
            }
            Self::Reply { reply, .. } => {
                let _result = reply.send(Err(error));
            }
        }
    }
}
