//! One read-only receipt observation, bound to the captured authenticated
//! connection and the same request the client originally submitted.

use serde::{Deserialize, Serialize};
use std::fmt;

use vessel_app_view::{
    connection::ConnectionContext,
    layout::{HostAlias, LayoutKey, TabId, WorkspaceDraftRef},
};
use vessel_proto::{
    Delivered, Delivery, ProtocolVersion,
    registry::RegistryRevision,
    timeline::{
        ObservePromptReceipt, ObservePromptReceiptReply, PromptDisposition, PromptReceipt,
        SubmissionAcceptedKind, SubmissionDelivery,
    },
    workspace::WorkspaceRoot,
};

/// The actual workspace tab that authorised the first input of a new session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkspacePromptSource {
    /// Durable draft identity, including canonical workspace and node.
    pub target: WorkspaceDraftRef,
    /// Original admitted machine book entry, checked again on reopen.
    pub machine: HostAlias,
    /// Layout that held the tab when the user sent the first message.
    pub layout: LayoutKey,
    /// Stable tab within the original layout.
    pub tab: TabId,
    /// Original registry backing.
    pub root: WorkspaceRoot,
    /// Registry revision admitted by explicit Start.
    pub revision: RegistryRevision,
}

/// Original request and the authenticated connection allowed to observe it.
#[derive(Clone, PartialEq, Eq)]
pub struct ReceiptLookup {
    /// The selected session's admitted node and transport epoch.
    pub connection: ConnectionContext,
    /// Exactly the request retained before sending.
    pub request: ObservePromptReceipt,
}

impl fmt::Debug for ReceiptLookup {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ReceiptLookup")
            .field("connection", &self.connection)
            .field("session", &self.request.request.session)
            .field("message", &self.request.request.message)
            .finish_non_exhaustive()
    }
}

/// The initial producer admits only direct starts. Other delivery policies
/// continue through their existing path until their durable owner is wired.
#[must_use]
pub fn identified_delivery(
    delivery: Delivery,
    protocol: ProtocolVersion,
    required: Option<ProtocolVersion>,
) -> Option<SubmissionDelivery> {
    match delivery {
        Delivery::Start if required.is_some_and(|since| protocol >= since) => {
            Some(SubmissionDelivery::Start)
        }
        Delivery::Start | Delivery::Queue | Delivery::Steer | Delivery::Interrupt => None,
    }
}

/// Only the original identified prompt's direct accepted result can settle
/// this client. It never inferred acceptance from a transcript or queue row.
#[must_use]
pub fn accepted(lookup: &ObservePromptReceipt, receipt: &PromptReceipt) -> Option<Delivered> {
    (lookup.request.message == receipt.message
        && lookup.request.delivery == SubmissionDelivery::Start
        && receipt.accepted
            == (SubmissionAcceptedKind::Prompt {
                disposition: PromptDisposition::Started,
            }))
    .then_some(Delivered::Started)
}

/// An unknown, missing, conflicted or refused observation cannot settle
/// the owner's pending prompt.
#[must_use]
pub fn observed(
    lookup: &ObservePromptReceipt,
    reply: &ObservePromptReceiptReply,
) -> Option<Delivered> {
    match reply {
        ObservePromptReceiptReply::Accepted { receipt, .. } => accepted(lookup, receipt),
        ObservePromptReceiptReply::Unobserved { .. }
        | ObservePromptReceiptReply::OutcomeUnknown { .. }
        | ObservePromptReceiptReply::KeyConflict { .. }
        | ObservePromptReceiptReply::Refused { .. } => None,
    }
}

#[cfg(test)]
mod tests;
