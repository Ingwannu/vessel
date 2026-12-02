//! Sending a direct Codex prompt and publishing the driver's exact local echo.

use vessel_proto::{ContentBlock, timeline::ClientMessageId};

use super::{AgentOutput, InputError, Pending, Reply, Session, TurnState, answer, mapper};
use crate::codex::protocol::TurnStartParams;

impl Session {
    pub(super) async fn prompt(
        &mut self,
        content: Vec<ContentBlock>,
        message: Option<ClientMessageId>,
        reply: Reply,
    ) {
        if self.turn != TurnState::Idle {
            answer(reply, Err(InputError::TurnInProgress));
            return;
        }
        let Some(thread) = self.thread.clone() else {
            answer(reply, Err(InputError::Closed));
            return;
        };
        let input = match mapper::user_input(&content) {
            Ok(input) => input,
            Err(error) => {
                answer(reply, Err(error));
                return;
            }
        };
        let params = TurnStartParams {
            thread_id: thread,
            input,
            approval_policy: self.mode.approval(),
            approvals_reviewer: self.mode.reviewer(),
            sandbox_policy: self.mode.sandbox_policy(),
        };
        if !self
            .request("turn/start", &params, Pending::TurnStart)
            .await
        {
            answer(reply, Err(InputError::Closed));
            return;
        }
        self.turn = TurnState::Starting { cancel: false };
        self.streamed.clear();
        self.announced.clear();
        self.cancelling = false;
        self.before = self.total;
        self.output(AgentOutput::started(content, message)).await;
        answer(reply, Ok(()));
    }
}
