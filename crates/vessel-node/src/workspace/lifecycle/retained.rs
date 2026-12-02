//! Registry-only changes validate the exact checkout before the writer settles.

use std::sync::Arc;

use chrono::Utc;
use vessel_proto::registry::{RegistryRevision, WorkspaceBacking};
use vessel_proto::{WorkspaceId, WorktreeId};
use vessel_store::StoreError;

use super::WorkspaceActors;
use crate::workspace::{WorkspaceError, Workspaces};

enum Transition {
    Archive,
    Restore,
}

impl Workspaces {
    /// Archive an exact idle workspace while retaining its managed checkout.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "the merge observer will supply its own admission before using this operation"
        )
    )]
    pub(crate) async fn archive_workspace_retaining_checkout(
        self: &Arc<Self>,
        workspace: WorkspaceId,
        expected: RegistryRevision,
        actors: &impl WorkspaceActors,
    ) -> Result<(), WorkspaceError> {
        self.transition_retained(workspace, expected, Transition::Archive, actors)
            .await
    }

    /// Restore the same existing checkout and its registry identity after reinspection.
    pub(crate) async fn restore_retained_workspace(
        self: &Arc<Self>,
        workspace: WorkspaceId,
        expected: RegistryRevision,
        actors: &impl WorkspaceActors,
    ) -> Result<(), WorkspaceError> {
        self.transition_retained(workspace, expected, Transition::Restore, actors)
            .await
    }

    async fn transition_retained(
        self: &Arc<Self>,
        workspace: WorkspaceId,
        expected: RegistryRevision,
        transition: Transition,
        actors: &impl WorkspaceActors,
    ) -> Result<(), WorkspaceError> {
        let record = self
            .store
            .registry_workspace(workspace)
            .await?
            .ok_or(StoreError::RegistryMissing(workspace))?;
        let descriptor = record.descriptor;
        if descriptor.revision != expected && Some(descriptor.revision) != expected.next() {
            return Err(StoreError::RegistryConflict.into());
        }
        let project = self.admit_project(descriptor.project).await?;
        let hold = match descriptor.backing {
            WorkspaceBacking::Managed { worktree } => Some(self.hold_idle_checkout(worktree)?),
            WorkspaceBacking::Local if matches!(transition, Transition::Restore) => None,
            WorkspaceBacking::Local => return Err(StoreError::RegistryConflict.into()),
        };
        let checked = self.resolve(descriptor.root()).await?;
        if checked.project != descriptor.project || checked.root.path() != descriptor.path.as_path()
        {
            return Err(StoreError::RegistryConflict.into());
        }
        let members = self.store.registry_members(workspace).await?;
        if members.iter().any(|member| actors.live(member.resource))
            || actors
                .occupied_folders()
                .iter()
                .any(|(_, cwd)| cwd.starts_with(&descriptor.path))
        {
            return Err(checkout_busy());
        }
        // A caller can drop its await after the writer receives the command.
        // Keep both guards with the tracked operation through the Store reply.
        let workspaces = Arc::clone(self);
        self.tasks
            .spawn(async move {
                let _project = project;
                let store = &workspaces.store;
                let result = match transition {
                    Transition::Archive => {
                        store
                            .archive_retained_workspace(workspace, expected, Utc::now())
                            .await
                    }
                    Transition::Restore => {
                        store.restore_retained_workspace(workspace, expected).await
                    }
                };
                drop(hold);
                result
            })
            .await
            .map_err(WorkspaceError::project_task)??;
        Ok(())
    }

    fn hold_idle_checkout(
        self: &Arc<Self>,
        worktree: WorktreeId,
    ) -> Result<CheckoutHold, WorkspaceError> {
        let mut state = self.state();
        let entry = state
            .worktrees
            .get_mut(&worktree)
            .ok_or(WorkspaceError::UnknownWorktree(worktree))?;
        if entry.running.is_some() || entry.starting > 0 {
            return Err(checkout_busy());
        }
        // Same physical start fence consumed by legacy place/hold_folder and setup.
        entry.running = Some(self.stop.child_token());
        Ok(CheckoutHold {
            workspaces: Arc::clone(self),
            worktree,
        })
    }
}

struct CheckoutHold {
    workspaces: Arc<Workspaces>,
    worktree: WorktreeId,
}

impl Drop for CheckoutHold {
    fn drop(&mut self) {
        if let Some(entry) = self.workspaces.state().worktrees.get_mut(&self.worktree) {
            entry.running = None;
        }
    }
}

fn checkout_busy() -> WorkspaceError {
    WorkspaceError::Busy("the workspace checkout is in use".to_owned())
}
