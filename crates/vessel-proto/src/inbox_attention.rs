//! Session badges are a rollup of the durable inbox, not log read watermarks.
//! Exact-entry reads must not consume unrelated unread permissions/questions.
use crate::{ProtocolVersion, SessionId, SessionInfo, inbox::InboxCount};
use serde::{Deserialize, Serialize};

/// Current agent state, ordered by urgency when several sessions share a badge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum AgentStateBucket {
    /// A request is awaiting a person's input, even after it has been seen.
    NeedsInput,
    /// The process or its current turn failed, independently of read state.
    Failed,
    /// The agent is doing work.
    Working,
    /// Unseen attention is ready for review.
    Review,
    /// No current work, failure, pending input or unseen attention.
    Done,
}

impl AgentStateBucket {
    /// All buckets in aggregate urgency order.
    pub const ALL: [Self; 5] = [
        Self::NeedsInput,
        Self::Failed,
        Self::Working,
        Self::Review,
        Self::Done,
    ];

    /// Use activity from the corresponding session snapshot and durable Inbox
    /// facts. Board/forge presentation must never turn a CI result into an
    /// unanswered provider request or into active provider work.
    #[must_use]
    pub fn of(info: &SessionInfo, attention: SessionAttention) -> Self {
        let activity = info.board.as_ref().map(|board| board.activity);
        if attention.waiting.get() > 0
            || (info.status == crate::SessionStatus::Running
                && activity == Some(crate::Activity::WaitingInput))
        {
            Self::NeedsInput
        } else if matches!(info.status, crate::SessionStatus::Failed { .. })
            || attention.failed.get() > 0
        {
            Self::Failed
        } else if info.status == crate::SessionStatus::Running
            && activity == Some(crate::Activity::Active)
        {
            Self::Working
        } else if attention.explicit_unread || attention.unread.get() > 0 {
            Self::Review
        } else {
            Self::Done
        }
    }

    /// Agent list priority puts running before initializing. Review and Done
    /// share the lowest priority after initialization.
    #[must_use]
    pub const fn list_priority(self, status: &crate::SessionStatus) -> u8 {
        match self {
            Self::NeedsInput => 0,
            Self::Failed => 1,
            Self::Working => 2,
            Self::Review | Self::Done if matches!(status, crate::SessionStatus::Starting) => 3,
            Self::Review | Self::Done => 4,
        }
    }
}

impl SessionInfo {
    /// Keep the version gate with the Inbox projection that owns the field.
    pub(crate) fn inbox_bucket_for_protocol(
        &self,
        mut projected: Option<Self>,
        protocol: ProtocolVersion,
    ) -> Option<Self> {
        if self.state_bucket.is_some()
            && !crate::lifecycle_version::visible(
                crate::notifications::ATTENTION_NOTIFICATIONS_PROTOCOL,
                protocol,
            )
        {
            projected.get_or_insert_with(|| self.clone()).state_bucket = None;
        }
        projected
    }
}

/// Maximum requested session identities in one bounded badge snapshot.
pub const ATTENTION_BATCH: usize = 256;

/// Read authoritative attention for specified sessions, including entries
/// outside the currently loaded sixteen-entry inbox page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(deny_unknown_fields)]
pub struct GetInboxAttention {
    /// At most `ATTENTION_BATCH` distinct session identities on this node.
    pub sessions: Vec<SessionId>,
}

/// Independent unread and waiting counts. A read request can remain waiting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct SessionAttention {
    /// Existing source session. Missing/deleted sessions are omitted.
    pub session: SessionId,
    /// All current inbox entries that have not been seen.
    pub unread: InboxCount,
    /// Deliberate whole-session unread mark, including an empty/pruned inbox.
    /// Exact-entry Seen and resolution do not clear this separate flag.
    #[serde(default)]
    pub explicit_unread: bool,
    /// All current requests awaiting a person, including seen ones.
    pub waiting: InboxCount,
    /// Current failed outcomes, independent of whether they have been read.
    pub failed: InboxCount,
}

/// A person's passive read through an actually observed exclusive watermark.
/// Never pin/archive/unread or answer; pending requests veto the operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(deny_unknown_fields)]
pub struct ReadInboxThrough {
    /// Session the person actually viewed.
    pub session: SessionId,
    /// Only source records strictly before this observed point may be read.
    pub through: crate::EventSeq,
}

#[cfg(test)]
mod tests;
