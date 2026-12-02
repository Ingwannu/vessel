//! Authenticated Paseo notification and account Usage boundaries.
//!
//! The transport hands over the original JSON envelope. These codecs retain
//! only the fields the desktop can display and never expose daemon error text.

mod feed;
mod presence;
mod usage;

pub use feed::{Attention, AttentionKind, Claims, Delivery, Feed, NoticeAgent, NoticeTopics};
pub use presence::{Presence, Visibility, presence};
pub use usage::{
    Balance, BalanceUnit, Detail, PreviousReport, QuotaTone, QuotaWindow, ReportId, ReportRead,
    ReportState, UsageObservation, UsageReport, daemon_usage_enabled, list_usage,
};

/// Why an authenticated notifications or Usage operation could not finish.
#[derive(Debug, thiserror::Error)]
pub enum NoticesError {
    /// Session request failed before a usable response arrived.
    #[error("daemon request failed")]
    Transport(#[from] super::transport::PaseoError),
    /// Message arrived with a payload outside the pinned wire contract.
    #[error("unexpected daemon response")]
    Wire(#[from] serde_json::Error),
    /// Daemon reported an operation-level Usage failure.
    #[error("the daemon could not list usage")]
    Usage,
    /// Unique usage request IDs have been exhausted.
    #[error("usage request IDs are exhausted")]
    RequestIdsExhausted,
    /// The streamed request did not complete in time.
    #[error("the usage request timed out")]
    UsageTimeout,
    /// The selected authenticated generation or consumer went away.
    #[error("the usage request was cancelled")]
    UsageCancelled,
    /// A broadcast overflow interrupted one report collection.
    #[error("usage reports arrived faster than the client could keep up")]
    UsageLagged,
    /// The receiver fell behind. The daemon cannot replay this live feed.
    #[error("live notifications were interrupted")]
    FeedLagged,
    /// The transport shut down before the next subscribed event.
    #[error("the notification connection closed")]
    FeedClosed,
}
