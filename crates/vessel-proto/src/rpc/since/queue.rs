//! Field admission for queue changes. An older peer could otherwise drop the
//! revision guard and remove a row the caller never approved.

use crate::conversation::GUARDED_QUEUE_REMOVE_PROTOCOL;
use crate::prompt_context::context_since;
use crate::{ProtocolVersion, QueueChange};

/// An ordinary change with no later content fields uses the method floor.
/// `None` means a field needs a protocol that has not been assigned.
pub(super) fn required(change: &QueueChange, method: ProtocolVersion) -> Option<u32> {
    match change {
        QueueChange::Remove {
            expected_revision: Some(_),
            ..
        } => Some(GUARDED_QUEUE_REMOVE_PROTOCOL?.get()),
        QueueChange::Edit { .. }
        | QueueChange::Move { .. }
        | QueueChange::Remove {
            expected_revision: None,
            ..
        }
        | QueueChange::SendNow { .. }
        | QueueChange::Hold
        | QueueChange::Resume
        | QueueChange::Clear => Some(
            context_since(change.content())
                .ok()?
                .unwrap_or(method.get()),
        ),
    }
}
