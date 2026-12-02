//! Retain the exact payload before dispatch. Direct starts can use the
//! negotiated receipt protocol; legacy delivery has no server lookup key.
use super::{
    Answer, SubmitFailure, WithFiles,
    local::{LocalFailure, PendingPrompt, Store},
    receipts::{ReceiptLookup, accepted, identified_delivery, observed},
};
use crate::{Event, State, connections::SelectedConnection};
use std::{sync::Arc, time::Duration};
use vessel_proto::{
    Delivered,
    timeline::{PROMPT_RECEIPT_PROTOCOL, SubmitPromptReply},
};

/// The link cannot hold command dispatch forever for a missing reply.
const DEADLINE: Duration = Duration::from_secs(30);

impl State {
    pub(crate) async fn prompt_files(&self, prompt: Arc<WithFiles>) {
        let result = async {
            if prompt.connection.node() != prompt.expected_node
                || prompt.connection.machine().as_str() != prompt.machine.as_str()
                || prompt
                    .recovery
                    .as_ref()
                    .and_then(|recovery| recovery.workspace.as_ref())
                    .is_some_and(|source| {
                        source.target.node != prompt.expected_node
                            || source.machine.as_str() != prompt.machine.as_str()
                    })
            {
                return Err(SubmitFailure::Target(super::TargetProblem::Admission(
                    vessel_app_view::connection::Refusal::Changed,
                )));
            }
            let client = self
                .selected_connection(&prompt.connection)
                .map_err(super::TargetProblem::Admission)?;
            let mut content = super::content(prompt.text.clone(), prompt.attachments.clone());
            // Each pill as a `context` block to a node at ADR 0124's
            // protocol, as text to an older one.
            let speaks = vessel_proto::prompt_context::PROMPT_CONTEXT_PROTOCOL
                .is_some_and(|since| client.protocol() >= since);
            if let Some(context) = &prompt.context {
                content.extend(
                    context
                        .attachments()
                        .map(|attachment| attachment.block(speaks)),
                );
            }
            content.extend(prompt.queued.iter().cloned());
            let checkpoint = if let Some(recovery) = &prompt.recovery {
                let record = PendingPrompt {
                    node: prompt.expected_node,
                    session: prompt.session,
                    message: prompt.message.clone(),
                    text: prompt.text.clone(),
                    draft_at: recovery.draft_at,
                    workspace: recovery.workspace.clone(),
                    content: content.clone(),
                    files: recovery.files.clone(),
                    delivery: prompt.delivery,
                    identified: identified_delivery(
                        prompt.delivery,
                        client.protocol(),
                        PROMPT_RECEIPT_PROTOCOL,
                    )
                    .is_some(),
                };
                Some(checkpoint(record).await?)
            } else {
                None
            };
            let lookup = checkpoint.as_ref().and_then(|(_, record)| record.lookup());
            let delivered = if let Some(lookup) = lookup {
                submit_identified(&client, &lookup).await?
            } else {
                tokio::time::timeout(
                    DEADLINE,
                    client.call(vessel_proto::conversation::PromptSession {
                        session: prompt.session,
                        content,
                        delivery: prompt.delivery,
                        notify: false,
                    }),
                )
                .await
                .map_err(|_elapsed| SubmitFailure::TimedOut)?
                .map_err(|error| SubmitFailure::Uncertain(super::selected::problem(&error)))?
            };
            if let Some((store, record)) = checkpoint {
                retain_acknowledgement(store, record, delivered).await;
            }
            Ok(delivered)
        }
        .await;
        self.emit(Event::Files(Answer::Submitted { prompt, result }))
            .await;
    }

    pub(crate) fn observe_attachment_prompt(&self, lookup: Box<ReceiptLookup>) {
        let selected = self.selected_connection(&lookup.connection);
        let events = self.events.clone();
        // A quiet peer must leave editing and checkpoint writes responsive.
        drop(tokio::spawn(async move {
            let accepted = match selected {
                Ok(client) => read_attachment_receipt(&client, &lookup).await,
                Err(_) => None,
            };
            let _closed = events
                .send(Event::Files(Answer::Receipt { lookup, accepted }))
                .await;
        }));
    }
}

async fn submit_identified(
    client: &SelectedConnection,
    lookup: &vessel_proto::timeline::ObservePromptReceipt,
) -> Result<Delivered, SubmitFailure> {
    let reply = tokio::time::timeout(DEADLINE, client.call(lookup.request.clone()))
        .await
        .map_err(|_elapsed| SubmitFailure::TimedOut)?
        .map_err(|error| SubmitFailure::Uncertain(super::selected::problem(&error)))?;
    match reply {
        SubmitPromptReply::Accepted { receipt } => {
            accepted(lookup, &receipt).ok_or(SubmitFailure::ReceiptUnconfirmed)
        }
        SubmitPromptReply::NotAdmitted { .. }
        | SubmitPromptReply::Refused { .. }
        | SubmitPromptReply::KeyConflict { .. }
        | SubmitPromptReply::Capacity { .. }
        | SubmitPromptReply::OutcomeUnknown { .. } => Err(SubmitFailure::ReceiptUnconfirmed),
    }
}

async fn read_attachment_receipt(
    client: &SelectedConnection,
    lookup: &ReceiptLookup,
) -> Option<Delivered> {
    let _delivery = identified_delivery(
        vessel_proto::Delivery::Start,
        client.protocol(),
        PROMPT_RECEIPT_PROTOCOL,
    )?;
    let reply = tokio::time::timeout(DEADLINE, client.call(lookup.request.clone()))
        .await
        .ok()?
        .ok()?;
    let delivered = observed(&lookup.request, &reply)?;
    let request = lookup.request.clone();
    let node = lookup.connection.node();
    tokio::task::spawn_blocking(move || Store::open()?.accept_observed(node, &request, delivered))
        .await
        .ok()?
        .ok()?;
    Some(delivered)
}

async fn checkpoint(record: PendingPrompt) -> Result<(Store, PendingPrompt), SubmitFailure> {
    let stored = tokio::task::spawn_blocking(move || {
        let store = Store::open()?;
        store.begin_prompt(record.clone())?;
        Ok::<_, LocalFailure>((store, record))
    })
    .await;
    if let Ok(Ok(stored)) = stored {
        Ok(stored)
    } else {
        tracing::warn!(
            "the attachment prompt was not dispatched because its checkpoint could not be kept"
        );
        Err(SubmitFailure::NotSent)
    }
}

async fn retain_acknowledgement(store: Store, record: PendingPrompt, delivered: Delivered) {
    let stored = tokio::task::spawn_blocking(move || store.accept_prompt(&record, delivered)).await;
    if !matches!(stored, Ok(Ok(()))) {
        tracing::warn!("the prompt acknowledgement could not be kept for restart recovery");
    }
}
