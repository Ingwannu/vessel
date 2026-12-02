//! Provider-neutral change events and one explicit subscription's lifetime.
//! The node owns session permissions, grouping and delivery. Keeping the
//! generation with both observations and the monitor lets the node reject
//! old results and Stop actions after a user subscribes again.

mod target;

use std::collections::HashSet;
use std::time::{Duration, Instant};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use vessel_proto::ChangeWatchId;
use vessel_proto::forge::{
    CheckName, CheckRun, CheckState, ChecksState, ForgeItemId, ForgeUrl, PullState, RepoRef,
    ReviewState, RunId, TimelineItem,
};
use vessel_proto::workspace::CommitId;

pub use target::{GitLabWatchBinding, WatchSnapshot, WatchTarget};

const DIGEST_WINDOW: Duration = Duration::from_secs(30);
// A complete GitHub timeline can contain 100 reviews, 100 conversation
// comments and 100 threads of 100 comments. Never evict IDs and redeliver them.
const MAX_ACTIVITY: usize = 10_200;
const MAX_DIGEST_EVENTS: usize = 128;

/// An idle monitor entry for the owning chat's Background work list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChangeMonitor<'a> {
    /// The current instance's stop identity.
    pub generation: ChangeWatchId,
    /// Canonical PR URL.
    pub url: &'a ForgeUrl,
    /// When this subscription began, irrespective of the last agent turn.
    pub started_at: DateTime<Utc>,
}

/// A digest fact. Review and comment text and provider-supplied URLs are
/// deliberately absent from material that will enter an agent's transcript.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChangeEvent {
    /// A check newly failed at this head.
    CheckFailed {
        /// The observed head.
        head: CommitId,
        /// Display only. The consumer must quote this as untrusted data.
        name: CheckName,
    },
    /// Checks became passing here, or passed on a new head.
    ChecksPassed(CommitId),
    /// A new conversation or review-thread comment.
    Comment(ForgeItemId),
    /// A new review, including approvals.
    Review(ForgeItemId, ReviewState),
    /// A new forge system note withdrew an approval or reset approvals.
    ApprovalChanged(ForgeItemId, ApprovalChange),
    /// The PR merged and the monitor ended.
    Merged,
    /// The PR closed and the monitor ended.
    Closed,
}

/// GitLab's approval changes have distinct meanings from human comments.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApprovalChange {
    /// One approval was removed.
    Removed,
    /// The forge reset previous approvals.
    Reset,
}

/// Whether an observation belongs to this subscription and advanced it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WatchUpdate {
    /// Accepted, including a terminal observation or an unchanged read.
    Applied,
    /// Another target or generation, or this monitor already ended.
    Stale,
    /// The provider did not cover all activity or checks. Keep the prior
    /// observation instead of treating omitted items as absent.
    Incomplete,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
enum CheckKey {
    Run(RunId),
    Status(CheckName),
}

impl From<&CheckRun> for CheckKey {
    fn from(check: &CheckRun) -> Self {
        check
            .run
            .map_or_else(|| Self::Status(check.name.clone()), Self::Run)
    }
}

fn failed_checks(snapshot: &WatchSnapshot) -> impl Iterator<Item = &CheckRun> {
    let checks = &snapshot.pull.checks;
    let runs = if checks.runs.is_empty() {
        &checks.failing
    } else {
        &checks.runs
    };
    runs.iter()
        .filter(|check| check.state == CheckState::Failed)
}

#[derive(Debug, Clone)]
struct Digest {
    observed_at: Instant,
    events: Vec<ChangeEvent>,
    omitted: bool,
}

/// State for one authorized subscriber. Use one in-flight read per target
/// and apply reads in order. The owner serializes updates and stop/delivery.
#[derive(Debug, Clone)]
pub struct ChangeWatch {
    generation: ChangeWatchId,
    target: WatchTarget,
    binding: Option<GitLabWatchBinding>,
    started_at: DateTime<Utc>,
    active: bool,
    head: CommitId,
    checks: ChecksState,
    failed: HashSet<CheckKey>,
    seen: HashSet<ForgeItemId>,
    pending: Option<Digest>,
}

/// The bounded baseline saved between node starts. Pending batches stay
/// in the owner until the actor accepts them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WatchCheckpoint {
    repo: RepoRef,
    url: ForgeUrl,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    binding: Option<GitLabWatchBinding>,
    started_at: DateTime<Utc>,
    head: CommitId,
    checks: ChecksState,
    failed: HashSet<CheckKey>,
    seen: HashSet<ForgeItemId>,
}

impl ChangeWatch {
    /// Seed the monitor from an open, complete read. Its initial history
    /// belongs in the caller's answer and never becomes a digest.
    #[must_use]
    pub fn start(
        generation: ChangeWatchId,
        snapshot: &WatchSnapshot,
        started_at: DateTime<Utc>,
    ) -> Option<Self> {
        if snapshot.pull.summary.state != PullState::Open || !snapshot.is_complete() {
            return None;
        }
        let seen: HashSet<_> = snapshot
            .timeline
            .items
            .iter()
            .map(|item| item.id().clone())
            .collect();
        if seen.len() > MAX_ACTIVITY {
            return None;
        }
        let failed = failed_checks(snapshot).map(CheckKey::from).collect();
        Some(Self {
            generation,
            target: snapshot.target.clone(),
            binding: snapshot.binding(),
            started_at,
            active: true,
            head: snapshot.pull.summary.head_commit.clone(),
            checks: snapshot.pull.checks.state,
            failed,
            seen,
            pending: None,
        })
    }

    /// Recover an active watch and its last checkpoint, rechecking its shape.
    #[must_use]
    pub fn restore(generation: ChangeWatchId, saved: WatchCheckpoint) -> Option<Self> {
        let target = WatchTarget::resolve(&saved.repo, &saved.url)?;
        if (saved.repo.kind == vessel_proto::forge::ForgeKind::Gitlab) != saved.binding.is_some()
            || saved.seen.len() > MAX_ACTIVITY
            || saved.failed.len() > vessel_proto::forge::Checks::MAX_RUNS
        {
            return None;
        }
        Some(Self {
            generation,
            target,
            binding: saved.binding,
            started_at: saved.started_at,
            active: true,
            head: saved.head,
            checks: saved.checks,
            failed: saved.failed,
            seen: saved.seen,
            pending: None,
        })
    }

    /// The baseline of an active monitor. A closed monitor is removed on disk.
    #[must_use]
    pub fn checkpoint(&self) -> Option<WatchCheckpoint> {
        self.active.then(|| WatchCheckpoint {
            repo: self.target.repo().clone(),
            url: self.target.url().clone(),
            binding: self.binding,
            started_at: self.started_at,
            head: self.head.clone(),
            checks: self.checks,
            failed: self.failed.clone(),
            seen: self.seen.clone(),
        })
    }

    /// The canonical subscription target, including while its final digest waits.
    #[must_use]
    pub const fn target(&self) -> &WatchTarget {
        &self.target
    }

    /// The numeric GitLab project and MR already authorized for this watch.
    #[must_use]
    pub const fn binding(&self) -> Option<GitLabWatchBinding> {
        self.binding
    }

    /// A live monitor persists between turns. It ends on Stop or closure.
    #[must_use]
    pub fn monitor(&self) -> Option<ChangeMonitor<'_>> {
        self.active.then_some(ChangeMonitor {
            generation: self.generation,
            url: self.target.url(),
            started_at: self.started_at,
        })
    }

    /// Stop this exact instance and withdraw its still-undelivered digest.
    /// The owner must authorize the caller and correlate the owning chat
    /// before consulting this generation.
    pub fn stop(&mut self, generation: ChangeWatchId) -> bool {
        if self.generation != generation || (!self.active && self.pending.is_none()) {
            return false;
        }
        self.active = false;
        self.pending = None;
        true
    }

    /// Apply the next provider observation to this exact instance.
    pub fn observe(
        &mut self,
        generation: ChangeWatchId,
        snapshot: &WatchSnapshot,
        now: Instant,
    ) -> WatchUpdate {
        if generation != self.generation
            || snapshot.target != self.target
            || snapshot.binding() != self.binding
            || !self.active
        {
            return WatchUpdate::Stale;
        }
        match snapshot.pull.summary.state {
            PullState::Open => self.observe_open(snapshot, now),
            PullState::Unknown => WatchUpdate::Incomplete,
            PullState::Merged | PullState::Closed => {
                self.active = false;
                let event = if snapshot.pull.summary.state == PullState::Merged {
                    ChangeEvent::Merged
                } else {
                    ChangeEvent::Closed
                };
                self.record(now, event);
                WatchUpdate::Applied
            }
        }
    }

    /// Offer the batch after its coalescing window and only between turns.
    /// The sink must synchronously return true only on successful admission
    /// by the session actor, under the same owner that processes Stop.
    /// A rejected or deferred offer leaves the batch available for retry.
    /// The sink's second argument signals omitted events at the batch limit.
    pub fn deliver_ready(
        &mut self,
        now: Instant,
        between_turns: bool,
        deliver: impl FnOnce(&[ChangeEvent], bool) -> bool,
    ) -> bool {
        let Some((events, omitted)) = self.ready_digest(now) else {
            return false;
        };
        if !between_turns || !deliver(events, omitted) {
            return false;
        }
        self.digest_admitted();
        true
    }

    /// Offer this only while the owner serializes admission with Stop.
    #[must_use]
    pub fn ready_digest(&self, now: Instant) -> Option<(&[ChangeEvent], bool)> {
        let digest = self.pending.as_ref()?;
        (now.saturating_duration_since(digest.observed_at) >= DIGEST_WINDOW)
            .then_some((&digest.events, digest.omitted))
            .map(|(events, omitted)| (events.as_slice(), omitted))
    }

    /// Retire the offered digest after the agent's actor accepted it.
    pub fn digest_admitted(&mut self) {
        self.pending = None;
    }

    fn observe_open(&mut self, snapshot: &WatchSnapshot, now: Instant) -> WatchUpdate {
        if !snapshot.is_complete() {
            return WatchUpdate::Incomplete;
        }
        let unseen: Vec<_> = snapshot
            .timeline
            .items
            .iter()
            .filter(|item| !self.seen.contains(item.id()))
            .collect();
        if self.seen.len().saturating_add(unseen.len()) > MAX_ACTIVITY {
            return WatchUpdate::Incomplete;
        }
        self.observe_checks(snapshot, now);
        for item in unseen {
            if self.seen.insert(item.id().clone()) {
                let event = match (item, snapshot.approval_changes.get(item.id())) {
                    (_, Some(change)) => ChangeEvent::ApprovalChanged(item.id().clone(), *change),
                    (TimelineItem::Review { id, state, .. }, None) => {
                        ChangeEvent::Review(id.clone(), *state)
                    }
                    (TimelineItem::Comment { id, .. }, None) => ChangeEvent::Comment(id.clone()),
                };
                self.record(now, event);
            }
        }
        WatchUpdate::Applied
    }

    fn observe_checks(&mut self, snapshot: &WatchSnapshot, now: Instant) {
        let head = &snapshot.pull.summary.head_commit;
        let changed_head = head != &self.head;
        if snapshot.pull.checks.state == ChecksState::Unknown {
            if changed_head {
                self.head.clone_from(head);
                self.checks = ChecksState::Unknown;
                self.failed.clear();
            }
            return;
        }
        let mut failed = HashSet::new();
        for check in failed_checks(snapshot) {
            let key = CheckKey::from(check);
            let newly_failed = changed_head || !self.failed.contains(&key);
            if failed.insert(key) && newly_failed {
                self.record(
                    now,
                    ChangeEvent::CheckFailed {
                        head: head.clone(),
                        name: check.name.clone(),
                    },
                );
            }
        }
        let checks = snapshot.pull.checks.state;
        if checks == ChecksState::Passing && (changed_head || self.checks != ChecksState::Passing) {
            self.record(now, ChangeEvent::ChecksPassed(head.clone()));
        }
        self.head.clone_from(head);
        self.checks = checks;
        self.failed = failed;
    }

    fn record(&mut self, now: Instant, event: ChangeEvent) {
        let digest = self.pending.get_or_insert_with(|| Digest {
            observed_at: now,
            events: Vec::new(),
            omitted: false,
        });
        if digest.events.len() < MAX_DIGEST_EVENTS {
            digest.events.push(event);
        } else {
            digest.omitted = true;
            if matches!(event, ChangeEvent::Closed | ChangeEvent::Merged) {
                drop(digest.events.pop());
                digest.events.push(event);
            }
        }
    }
}

#[cfg(test)]
#[cfg(feature = "fake")]
mod tests;
