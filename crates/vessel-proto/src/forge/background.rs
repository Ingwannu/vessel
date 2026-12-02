//! Explicit PR/MR subscriptions and their idle Background work rows.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::{Checks, ForgeUrl, PullSummary};
use crate::id::ChangeWatchId;
use crate::{ProtocolVersion, SessionId};

/// Assigned when both ends ship the explicit watch and its monitor controls.
pub const CHANGE_REQUEST_WATCH_PROTOCOL: Option<ProtocolVersion> = Some(ProtocolVersion::new(57));

/// Watch a change request for the agent authenticated on this connection.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct StartChangeWatch {
    /// HTTPS provider link. The node binds it to the caller's authorized repository.
    pub url: ForgeUrl,
}

/// Cancel an explicit watch of the authenticated agent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct StopOwnChangeWatch {
    /// A link for the exact same change request.
    pub url: ForgeUrl,
}

/// What the provider last verified at admission.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct WatchStarted {
    /// The canonical change request link.
    pub url: ForgeUrl,
    /// State, head and review decision.
    pub pull: PullSummary,
    /// Individual checks and their rollup.
    pub checks: Checks,
    /// An open request with a complete baseline was kept.
    pub subscribed: bool,
    /// The bounded provider view is incomplete or a current refresh failed.
    pub stale: bool,
}

/// A stop can find that the requested instance already ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct WatchStopped {
    /// This operation removed an existing watch.
    pub removed: bool,
}

/// List the background monitors for this chat.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct ListBackgroundWork {
    /// The chat being shown.
    pub session: SessionId,
    /// If present, wait briefly while this exact visible list is unchanged.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub known: Option<Vec<BackgroundMonitor>>,
}

/// Stop exactly the monitor instance previously shown in this chat.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct StopBackgroundWork {
    /// The chat the monitor belongs to.
    pub session: SessionId,
    /// The exact registration, even if a later watch has the same URL.
    pub watch: ChangeWatchId,
}

/// An idle monitor. Its presence never makes the conversation Running.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct BackgroundMonitor {
    /// The identity to use for Stop.
    pub watch: ChangeWatchId,
    /// The canonical change request link shown in the chat.
    pub url: ForgeUrl,
    /// The start time of the subscription.
    pub started_at: DateTime<Utc>,
    /// The last observation was unavailable or incomplete.
    pub stale: bool,
}

/// The complete current list for one chat.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct BackgroundWork {
    /// Idle monitors, ordered by start time.
    pub monitors: Vec<BackgroundMonitor>,
}
