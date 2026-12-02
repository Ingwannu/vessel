//! Observe retained receipts under the caller's authenticated creator.

use super::{Connection, NodeService, wire};
use crate::profiles::launch::creator;
use vessel_proto::{
    WireError,
    timeline::{ObservePromptReceipt, ObservePromptReceiptReply, SubmitPrompt, SubmitPromptReply},
};

impl NodeService {
    pub(crate) async fn submit_prompt(
        &self,
        connection: &Connection,
        request: SubmitPrompt,
    ) -> Result<SubmitPromptReply, WireError> {
        self.sessions
            .submit_identified_prompt(
                request,
                creator(connection.principal()),
                connection.operation(),
            )
            .await
            .map_err(|error| wire(&error))
    }

    pub(crate) async fn observe_prompt_receipt(
        &self,
        connection: &Connection,
        request: ObservePromptReceipt,
    ) -> Result<ObservePromptReceiptReply, WireError> {
        // Verify the session still belongs to this node before consulting its
        // receipt namespace. A read never takes a reservation or wakes a session.
        let _session = self
            .sessions
            .find(request.request.session)
            .await
            .map_err(|error| wire(&error))?;
        self.sessions
            .store()
            .observe_prompt_receipt(request, creator(connection.principal()))
            .await
            .map_err(|error| wire(&error.into()))
    }
}

#[cfg(test)]
mod tests;
