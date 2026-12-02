//! Settle unsent worktree requests with the correlation their screens expect.

use vessel_app_view::workspace::problem::Problem;

use super::super::WorktreeAsk;
use super::{Answer, no};

pub(super) fn refused(ask: WorktreeAsk, problem: &Problem) -> Answer {
    match ask {
        WorktreeAsk::List(ask) => Answer::Worktrees {
            project: ask.project,
            result: no(problem),
        },
        WorktreeAsk::Snapshots(project) => Answer::Snapshots {
            project,
            result: no(problem),
        },
        WorktreeAsk::DropSnapshot(ask) => Answer::Dropped {
            ask,
            result: no(problem),
        },
        WorktreeAsk::RunSetup(worktree) => Answer::SetupStarted {
            worktree,
            result: no(problem),
        },
        WorktreeAsk::Remove(ask) => Answer::Removed {
            ask,
            result: no(problem),
        },
    }
}
