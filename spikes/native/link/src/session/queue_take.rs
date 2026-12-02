//! Dispatch a destructive take only through the connection that showed the row.

use crate::connections::{RequestFailure, SelectedConnection};
use std::time::Duration;
use vessel_proto::conversation::ChangeQueue;
use vessel_proto::{ErrorCode, QueueChange, QueueEntryId, SessionId};

use super::{ActFailed, Acted, act_failed};

pub(super) fn unavailable() -> ActFailed {
    ActFailed {
        code: Some(ErrorCode::Unavailable),
        message: "The queued prompt's original connection is no longer available".to_owned(),
    }
}

pub(super) async fn take_queue(
    selected: Option<SelectedConnection>,
    session: SessionId,
    entry: QueueEntryId,
    revision: u32,
) -> Result<Acted, ActFailed> {
    let selected = selected.ok_or_else(unavailable)?;
    let request = ChangeQueue {
        session,
        change: QueueChange::Remove {
            entry,
            expected_revision: Some(revision),
        },
    };
    match tokio::time::timeout(Duration::from_secs(30), selected.call(request)).await {
        Ok(Ok(_)) => Ok(Acted::Done),
        Ok(Err(RequestFailure::Call(error))) => Err(act_failed(error)),
        // A retirement after dispatch or a timeout does not tell us whether
        // the original actor applied the removal. Never retry on another peer.
        Ok(Err(RequestFailure::Refused(_))) | Err(_) => {
            Err(act_failed(vessel_client::CallError::Disconnected))
        }
    }
}
