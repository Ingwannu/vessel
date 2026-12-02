//! Digest admission shares the actor with user prompts to avoid queueing
//! background work ahead of a turn the user already submitted.

use tokio::sync::oneshot;
use vessel_proto::ContentBlock;

use crate::error::SessionError;
use crate::structured::StructuredActor;

/// A daemon-owned digest. It never enters the normal prompt queue.
#[derive(Debug)]
pub(crate) struct BackgroundPrompt {
    pub(crate) generation: vessel_proto::restart::RestartGeneration,
    pub(crate) content: Vec<ContentBlock>,
    pub(crate) reply: oneshot::Sender<Result<bool, SessionError>>,
}

impl StructuredActor {
    /// Check the turn and queue on the actor, at the same admission point as
    /// a person's prompt. A busy actor leaves the digest with its owner.
    pub(crate) async fn deliver_background(&mut self, order: BackgroundPrompt) {
        let accepted = if self.desk.running()
            || !self.desk.queue.is_empty()
            || self.desk.queue.is_held()
            || self.wake_failed()
        {
            Ok(false)
        } else {
            self.desk.admission = order.generation;
            let before = self.desk.started();
            let result = self.start(order.content).await;
            if self.desk.started() == before {
                result.map(|()| true)
            } else {
                // The driver accepted a turn even if recording its restart
                // receipt subsequently failed. Retrying would duplicate it.
                Ok(true)
            }
        };
        let _gone = order.reply.send(accepted);
    }
}
