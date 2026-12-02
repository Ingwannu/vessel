//! Preserve the first Send's checkout identity through registration and retries.

use vessel_app_link::creation::Target;
use vessel_app_view::creation::{Flow, Stage, Ticket};
use vessel_proto::registry::CreateWorkspaceSession;
use vessel_proto::workspace::{SessionPlace, WorkspaceRoot};
use vessel_proto::{HarnessRef, SessionMode, SessionSpec};

use super::{WorkspaceDraft, WorkspaceDraftAdmission};

/// Retry the registered session after an initial-input failure, preserving its placement.
pub(super) fn workspace_target(
    entry: &mut WorkspaceDraft,
    admission: &WorkspaceDraftAdmission,
    workspace: vessel_proto::WorkspaceId,
    harness: Option<HarnessRef>,
) -> Option<(Ticket, Target)> {
    if let Flow::Failed {
        ticket,
        stage: Stage::InitialInput,
        ..
    } = entry.creation.flow
        && let Some(card) = &entry.creation.registered
    {
        return Some((ticket, Target::Registered(card.session)));
    }
    let spec = SessionSpec::new(
        harness?,
        SessionMode::Structured {
            model: None,
            resume: None,
            options: Vec::new(),
        },
    );
    entry.creation.allocate().map(|ticket| {
        (
            ticket,
            Target::Workspace(CreateWorkspaceSession {
                node: admission.connection.node(),
                workspace,
                expected: admission.revision,
                root: admission.scope.root,
                spec: Box::new(spec),
            }),
        )
    })
}

/// Accept a receipt only for the same project root or worktree the draft recorded.
pub(super) fn placed_in(session: &vessel_proto::SessionInfo, root: WorkspaceRoot) -> bool {
    match (session.spec.place.as_deref(), root) {
        (
            Some(SessionPlace::Project { project, dir: None }),
            WorkspaceRoot::Project { project: expected },
        ) => *project == expected,
        (
            Some(SessionPlace::Worktree { worktree }),
            WorkspaceRoot::Worktree { worktree: expected },
        ) => *worktree == expected,
        (None | Some(SessionPlace::Project { .. } | SessionPlace::Worktree { .. }), _) => false,
    }
}
