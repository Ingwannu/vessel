//! A sidebar row's status in Paseo's buckets (TRACKER 662/663,
//! `utils/sidebar-agent-state.ts`): needs input, failed, running,
//! attention (finished and not seen), done; and a project's aggregate, the
//! most urgent of its sessions (`getProjectStatusBadgeContent`'s input).
//!
//! [Decision Log]
//! - Purpose: a session's row and its project's badge say the same status
//!   in Paseo's words and marks.
//! - Choice: use the node's activity and durable Inbox state when present.
//!   Peers without a bucket retain their card-based indicator. A project's
//!   aggregate uses urgency, with Working ahead of Review so work remains
//!   visible even when some child rows wait to be reviewed.
//! - Cost: a project's sessions are those whose node names the project
//!   (`runs_in`, protocol 10); a session started outside any project
//!   counts for none.

use vessel_proto::ProjectId;

use super::listed;
use crate::attention::{AgentContribution, Bucket, workspace};
use crate::board::{Card, Fleet, Phrase, RunsIn};
use crate::prefs::SidebarView;

impl<'a> crate::localization::Sidebar<'a> {
    /// Used for the status heading, badge and accessible row names.
    #[must_use]
    pub fn bucket(self, bucket: Bucket) -> &'a str {
        match bucket {
            Bucket::NeedsInput => self.status_needs_input(),
            Bucket::Failed => self.status_failed(),
            Bucket::Working => self.status_running(),
            Bucket::Review => self.status_review(),
            Bucket::Done => self.status_done(),
        }
    }
}

/// The staged Inbox's group order, shared by the Status list and its keys.
/// Review stays ahead of work because the person can act on it now.
pub(super) const GROUP_ORDER: [Bucket; 5] = [
    Bucket::NeedsInput,
    Bucket::Failed,
    Bucket::Review,
    Bucket::Working,
    Bucket::Done,
];

/// What a session runs in, for the glyph a failed row shows (Paseo's
/// `workspaceKind`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkspaceKind {
    /// A project's own folder (Paseo's `local_checkout`, a `Monitor`).
    Checkout,
    /// One of a project's worktrees (a `FolderGit2`).
    Worktree,
    /// A folder outside any project (a `Folder`).
    Folder,
}

impl Card {
    /// Its row's bucket.
    #[must_use]
    pub fn bucket(&self) -> Bucket {
        if let Some(bucket) = self.detail.state_bucket {
            bucket.into()
        } else if self.needs_you() {
            Bucket::NeedsInput
        } else if self.detail.failure.is_some() {
            Bucket::Failed
        } else if self.is_working() || (self.live && self.detail.process == Phrase::Starting) {
            // Starting and working are both busy: one ring (Paseo's
            // `loading` resolves to running).
            Bucket::Working
        } else if self.detail.marks.unread {
            Bucket::Review
        } else {
            Bucket::Done
        }
    }

    /// What it runs in.
    #[must_use]
    pub const fn workspace_kind(&self) -> WorkspaceKind {
        match self.detail.runs_in {
            Some(RunsIn::Worktree(_)) => WorkspaceKind::Worktree,
            Some(RunsIn::Checkout(_)) => WorkspaceKind::Checkout,
            None => WorkspaceKind::Folder,
        }
    }
}

impl Fleet {
    /// `project`'s status on `machine`: the most urgent bucket of its
    /// sessions the sidebar lists (`view`); done when it has none; `None`
    /// for a machine not in the book.
    #[must_use]
    pub fn project_bucket(
        &self,
        machine: &str,
        project: ProjectId,
        view: SidebarView,
    ) -> Option<Bucket> {
        let machine = self.machines.iter().find(|each| each.name == machine)?;
        let sessions = listed(&machine.sessions, view)
            .into_iter()
            .filter(|card| card.detail.runs_in.map(RunsIn::project) == Some(project))
            .map(|card| AgentContribution::Root(card.bucket()));
        workspace(sessions, [])
    }
}
