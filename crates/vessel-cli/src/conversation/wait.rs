//! Wait on a structured session's own activity and cursor without sending
//! it any input. Its log stream bridges the gap after the initial snapshot.

use std::num::NonZeroU32;
use std::time::Duration;
use vessel_client::NodeClient;
use vessel_proto::{Activity, AgentEvent, SessionEvent, SessionInfo, SessionMode, SessionStatus};

use crate::{error::CliError, io, selector::SessionSelector};

#[derive(Debug, thiserror::Error)]
pub(crate) enum WaitError {
    /// Avoid treating an absent activity field as evidence that the turn ended.
    #[error("the node did not report structured session activity")]
    NoActivity,
    /// The node stopped delivering log records before a state was confirmed.
    #[error("the event stream ended before session activity settled")]
    StreamEnded,
    /// The session or the turn failed while the command was observing it.
    #[error("session failed: {0}")]
    Failed(String),
    /// The caller's deadline expired; the pending turn is still independent.
    #[error("session did not settle within the {seconds}s limit")]
    Timeout {
        /// The caller's budget, measured after connecting.
        seconds: NonZeroU32,
        /// The deadline supplied by Tokio.
        #[source]
        source: tokio::time::error::Elapsed,
    },
}

#[derive(Clone, Copy)]
enum Settled {
    Idle,
    NeedsInput,
    Ended,
}

impl Settled {
    const fn word(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::NeedsInput => "needs-input",
            Self::Ended => "ended",
        }
    }
}

/// The existing selector preserves the same node/ID semantics as other
/// session commands. Expiry stops only this follower.
pub(super) async fn print(
    client: &NodeClient,
    session: &SessionSelector,
    timeout: Option<NonZeroU32>,
) -> Result<(), CliError> {
    let observe = async {
        let info = session.resolve(client).await?;
        let state = settled(client, &info).await?;
        Ok::<_, CliError>((info.id, state))
    };
    let (id, state) = if let Some(seconds) = timeout {
        tokio::time::timeout(Duration::from_secs(u64::from(seconds.get())), observe)
            .await
            .map_err(|source| WaitError::Timeout { seconds, source })??
    } else {
        observe.await?
    };
    Ok(io::out(format!("{} {id}\n", state.word()).as_bytes()).await?)
}

async fn settled(client: &NodeClient, initial: &SessionInfo) -> Result<Settled, CliError> {
    if matches!(initial.spec.mode, SessionMode::Terminal { .. }) {
        return Err(CliError::Usage(
            "session wait requires a structured session",
        ));
    }
    if let Some(state) = observed(initial)? {
        return Ok(state);
    }
    let mut stream = client.follow(initial.id, initial.next_seq).await?;
    while let Some(record) = stream.next().await {
        let event = record?.event;
        if let SessionEvent::Agent {
            event: AgentEvent::TurnFailed { message },
        } = event
        {
            return Err(WaitError::Failed(message).into());
        }
        if boundary(&event)
            && let Some(state) = observed(&client.session(initial.id).await?)?
        {
            return Ok(state);
        }
    }
    observed(&client.session(initial.id).await?)?.ok_or(WaitError::StreamEnded.into())
}

fn observed(info: &SessionInfo) -> Result<Option<Settled>, WaitError> {
    match &info.status {
        SessionStatus::Starting => Ok(None),
        SessionStatus::Failed { message, .. } => Err(WaitError::Failed(message.clone())),
        SessionStatus::Exited { .. } | SessionStatus::Interrupted => Ok(Some(Settled::Ended)),
        SessionStatus::Running => {
            let board = info.board.as_ref().ok_or(WaitError::NoActivity)?;
            Ok(match board.activity {
                Activity::Active => None,
                Activity::Idle => Some(Settled::Idle),
                Activity::WaitingInput => Some(Settled::NeedsInput),
                Activity::Exited => Some(Settled::Ended),
            })
        }
    }
}

/// A completed turn may already have yielded to a queued turn. Recheck the
/// current activity at these boundaries so ordinary output never drives RPCs.
fn boundary(event: &SessionEvent) -> bool {
    matches!(
        event,
        SessionEvent::Status { .. }
            | SessionEvent::Agent {
                event: AgentEvent::TurnEnded { .. }
                    | AgentEvent::PermissionRequested(_)
                    | AgentEvent::QuestionAsked(_),
            }
    )
}
