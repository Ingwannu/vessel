//! Recognize Git initialized outside Vessel while preserving a project's registration.

use std::sync::Arc;

use vessel_proto::workspace::{ProjectInfo, ProjectState, WorkspaceRoot};

use super::adding::canonical;
use crate::workspace::{WorkspaceError, Workspaces};

fn can_classify(info: &ProjectInfo) -> bool {
    !info.git && matches!(info.state, ProjectState::Ready)
}

impl Workspaces {
    pub(super) async fn reconcile_project_git(
        self: &Arc<Self>,
        known: &ProjectInfo,
    ) -> Result<Option<ProjectInfo>, WorkspaceError> {
        // Ordinary folders need only a marker check. Git itself verifies the
        // exact root before changing a stored registration.
        if !can_classify(known)
            || self.git.is_none()
            || tokio::fs::symlink_metadata(known.root.join(".git"))
                .await
                .is_err()
        {
            return Ok(None);
        }
        let capacity = self.project_operation_capacity()?;
        let owner = Arc::clone(self);
        let id = known.id;
        self.tasks
            .spawn(async move {
                // Finish publishing a durable change even if the read was cancelled.
                let _capacity = capacity;
                let _serial = owner.project_registrations.lock().await;
                let current = owner
                    .state()
                    .projects
                    .get(&id)
                    .map(|entry| entry.info.clone())
                    .ok_or(WorkspaceError::UnknownProject(id))?;
                owner.classify_registered_git(current).await.map(Some)
            })
            .await
            .map_err(WorkspaceError::project_task)?
    }

    /// Called under project registration admission so removal cannot race publication.
    pub(super) async fn classify_registered_git(
        &self,
        mut info: ProjectInfo,
    ) -> Result<ProjectInfo, WorkspaceError> {
        let Some(git) = self.git.as_ref().filter(|_| can_classify(&info)) else {
            return Ok(info);
        };
        let selected = WorkspaceRoot::Project { project: info.id };
        let resolved = self.resolve(selected).await?;
        let root = resolved.root.path();
        let Some(top) = git.toplevel(root).await? else {
            return Ok(info);
        };
        if canonical(top).await.as_path() != root {
            return Ok(info);
        }
        info.git = true;
        info.default_branch = git.default_branch(root).await.ok().flatten();
        info.revision = info.revision.wrapping_add(1);
        self.save_project(info.clone()).await?;
        let mut state = self.state();
        let entry = state
            .projects
            .get_mut(&info.id)
            .ok_or(WorkspaceError::UnknownProject(info.id))?;
        entry.info = info.clone();
        let _receivers = entry.revision.send_replace(info.revision);
        Ok(info)
    }
}
