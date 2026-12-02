//! Registry-only transitions for exact retained workspace backing.

use chrono::{DateTime, Utc};
use rusqlite::{Connection, OptionalExtension as _, params};
use vessel_proto::WorkspaceId;
use vessel_proto::registry::{
    RegistryRevision, WorkspaceBacking, WorkspaceLifecycle, WorkspaceVisibility,
};
use vessel_proto::workspace::{ProjectInfo, ProjectState, WorktreeInfo};

use super::{RegistryChange, ReservationStage, archive_claim, decode, read, write};
use crate::StoreError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RetainedTransition {
    Archive { at: DateTime<Utc> },
    Restore,
}

impl RetainedTransition {
    fn reached(self, state: &WorkspaceLifecycle) -> bool {
        matches!(
            (self, state),
            (Self::Archive { .. }, WorkspaceLifecycle::Archived { .. })
                | (Self::Restore, WorkspaceLifecycle::Active)
        )
    }
}

pub(super) fn apply(
    connection: &Connection,
    workspace: WorkspaceId,
    expected: RegistryRevision,
    transition: RetainedTransition,
) -> Result<RegistryChange, StoreError> {
    let mut record =
        read::workspace(connection, workspace)?.ok_or(StoreError::RegistryMissing(workspace))?;
    let next = expected
        .next()
        .ok_or(StoreError::RegistryRevisionExhausted)?;
    match record.descriptor.backing {
        WorkspaceBacking::Managed { .. } => verify_backing(connection, &record.descriptor)?,
        WorkspaceBacking::Local if transition == RetainedTransition::Restore => {
            verify_local_backing(connection, &record)?;
        }
        WorkspaceBacking::Local => return Err(StoreError::RegistryConflict),
    }
    if record.descriptor.revision == next && transition.reached(&record.descriptor.lifecycle) {
        return Ok(RegistryChange::Unchanged);
    }
    if record.descriptor.revision != expected || archive_claim(connection, workspace)?.is_some() {
        return Err(StoreError::RegistryConflict);
    }
    require_members_settled(connection, workspace)?;
    record.descriptor.lifecycle = match (transition, &record.descriptor.lifecycle) {
        (RetainedTransition::Archive { at }, WorkspaceLifecycle::Active) => {
            WorkspaceLifecycle::Archived { at }
        }
        (RetainedTransition::Restore, WorkspaceLifecycle::Archived { .. }) => {
            WorkspaceLifecycle::Active
        }
        (
            RetainedTransition::Archive { .. },
            WorkspaceLifecycle::Archiving { .. }
            | WorkspaceLifecycle::Restoring { .. }
            | WorkspaceLifecycle::Archived { .. },
        )
        | (
            RetainedTransition::Restore,
            WorkspaceLifecycle::Active
            | WorkspaceLifecycle::Archiving { .. }
            | WorkspaceLifecycle::Restoring { .. },
        ) => return Err(StoreError::RegistryConflict),
    };
    record.descriptor.revision = next;
    write::put(connection, &record, Some(expected))?;
    Ok(RegistryChange::Changed)
}

fn verify_backing(
    connection: &Connection,
    descriptor: &vessel_proto::registry::WorkspaceDescriptor,
) -> Result<(), StoreError> {
    let WorkspaceBacking::Managed { worktree } = descriptor.backing else {
        return Err(StoreError::RegistryConflict);
    };
    let owned = read::reservation(connection, descriptor.id)?.is_some_and(|reserved| {
        reserved.stage == ReservationStage::Ready
            && reserved.worktree == Some(worktree)
            && reserved.intent.project == descriptor.project
    });
    if !owned || super::worktree_reference(connection, worktree, Some(descriptor.id))?.is_some() {
        return Err(StoreError::RegistryConflict);
    }
    let info: Option<String> = connection
        .query_row(
            "SELECT info FROM worktrees WHERE id=?1 AND project=?2 AND NOT EXISTS
         (SELECT 1 FROM schedule_run_bindings WHERE workspace=?3)",
            params![
                worktree.to_string(),
                descriptor.project.to_string(),
                descriptor.id.to_string()
            ],
            |row| row.get(0),
        )
        .optional()?;
    let info: WorktreeInfo = decode(&info.ok_or(StoreError::RegistryConflict)?)?;
    if info.id != worktree
        || info.project != descriptor.project
        || info.path != descriptor.path
        || info.created_for.is_some()
    {
        return Err(StoreError::RegistryConflict);
    }
    Ok(())
}

// A local restore carries no checkout reservation. The live registered project
// and the archive's original path are its backing and must still agree here.
fn verify_local_backing(
    connection: &Connection,
    record: &super::RegistryRecord,
) -> Result<(), StoreError> {
    let descriptor = &record.descriptor;
    if record.recovery.is_some() || descriptor.visibility != WorkspaceVisibility::Foreground {
        return Err(StoreError::RegistryConflict);
    }
    let project: Option<String> = connection
        .query_row(
            "SELECT info FROM projects WHERE id=?1 AND NOT EXISTS
             (SELECT 1 FROM schedule_run_bindings WHERE workspace=?2)",
            params![descriptor.project.to_string(), descriptor.id.to_string()],
            |row| row.get(0),
        )
        .optional()?;
    let info: ProjectInfo = decode(&project.ok_or(StoreError::RegistryConflict)?)?;
    if info.id != descriptor.project
        || info.root != descriptor.path
        || info.state != ProjectState::Ready
    {
        return Err(StoreError::RegistryConflict);
    }
    Ok(())
}

fn require_members_settled(
    connection: &Connection,
    workspace: WorkspaceId,
) -> Result<(), StoreError> {
    // Empty runtime tables after a crash cannot substitute for the exact join receipt.
    let busy: bool = connection.query_row(
        "SELECT EXISTS(SELECT 1 FROM workspace_registry_resources WHERE workspace=?1
          AND (stage IN ('pending','uncertain') OR (stage='ready' AND joined=0)))",
        [workspace.to_string()],
        |row| row.get(0),
    )?;
    if busy {
        Err(StoreError::RegistryConflict)
    } else {
        Ok(())
    }
}
