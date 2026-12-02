//! Authenticated workspace lookup, archive and recovery. Directory identity
//! always comes from the daemon registry, never from a remembered path.

use std::collections::HashSet;

use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json};

use super::{DirectoryError, ProjectDirectory, ProjectId, Workspace, WorkspaceId};

/// Current checkout risk from the daemon's live Git status read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArchiveRisk {
    /// Uncommitted changes that a managed worktree removal can delete.
    pub dirty: bool,
    /// Commits ahead of the configured upstream, when the daemon knows.
    pub ahead: Option<u64>,
}

/// The daemon's current policy for reopening a known archived workspace.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(
    tag = "kind",
    rename_all = "snake_case",
    rename_all_fields = "camelCase"
)]
pub enum Recovery {
    /// The host can unarchive the directory or recreate its managed worktree.
    Recoverable {
        /// The exact archived workspace to restore.
        workspace_id: WorkspaceId,
        /// Its current name, which can outlive the local active tab.
        workspace_name: String,
        /// Action chosen by the recovery service, rather than the desktop.
        action: RecoveryAction,
        /// Branch the daemon can use for a managed worktree.
        branch: Option<String>,
    },
    /// The host has no available restore plan for that identity.
    Unavailable {
        /// The identity inspected by the daemon.
        workspace_id: WorkspaceId,
        /// Machine-readable refusal reason.
        reason: String,
        /// Current refusal for the user.
        message: String,
    },
}

/// The recovery service decides whether checkout recreation is needed.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RecoveryAction {
    /// Existing directory can be unarchived.
    Unarchive,
    /// Managed worktree must be recreated by the host.
    Restore,
}

impl Recovery {
    fn id(&self) -> &WorkspaceId {
        match self {
            Self::Recoverable { workspace_id, .. } | Self::Unavailable { workspace_id, .. } => {
                workspace_id
            }
        }
    }
}

impl ProjectDirectory {
    /// Resolve remembered workspace IDs inside their authenticated project.
    ///
    /// # Errors
    /// The directory was unavailable or repeated a pagination cursor.
    pub async fn find_workspaces(
        &self,
        project: &ProjectId,
        ids: &HashSet<WorkspaceId>,
    ) -> Result<Vec<Workspace>, DirectoryError> {
        let mut seen = HashSet::new();
        let mut remaining = ids.clone();
        let mut result = Vec::with_capacity(ids.len());
        let mut cursor = None;
        while !remaining.is_empty() {
            let page = self.workspaces(project, cursor.as_ref()).await?;
            result.extend(
                page.entries
                    .into_iter()
                    .filter(|row| remaining.remove(&row.id)),
            );
            let Some(next) = page.next else { break };
            if !seen.insert(next.clone()) {
                return Err(DirectoryError::Incomplete);
            }
            cursor = Some(next);
        }
        Ok(result)
    }

    /// Read the current risk before asking to archive a workspace.
    ///
    /// # Errors
    /// The checkout status was unavailable or referred to another directory.
    pub async fn archive_risk(&self, workspace: &Workspace) -> Result<ArchiveRisk, DirectoryError> {
        let result: CheckoutStatus = self
            .lifecycle_request(
                json!({"type": "checkout_status_request", "cwd": workspace.directory.as_str()}),
                "checkout_status_response",
            )
            .await?;
        if result.cwd != workspace.directory.as_str() {
            return Err(DirectoryError::Incomplete);
        }
        if let Some(error) = result.error {
            return Err(DirectoryError::Refused(error.message));
        }
        Ok(ArchiveRisk {
            dirty: result.is_dirty.unwrap_or_default(),
            ahead: result.ahead_of_origin,
        })
    }

    /// Ask the owning daemon to archive an exact workspace and await its receipt.
    ///
    /// # Errors
    /// The daemon rejected or did not acknowledge the workspace archive.
    pub async fn archive_workspace(&self, id: &WorkspaceId) -> Result<(), DirectoryError> {
        let response: ArchiveReply = self
            .lifecycle_request(
                json!({"type": "archive_workspace_request", "workspaceId": id.as_str()}),
                "archive_workspace_response",
            )
            .await?;
        if response.workspace_id != *id {
            return Err(DirectoryError::Incomplete);
        }
        super::required(
            response.archived_at.filter(|_| !response.canceled),
            response.error,
        )
        .map(drop)
    }

    /// Inspect an archived identity, including a workspace that has no agents.
    ///
    /// # Errors
    /// The daemon could not inspect the requested identity.
    pub async fn inspect_recovery(&self, id: &WorkspaceId) -> Result<Recovery, DirectoryError> {
        let response: Inspected = self
            .lifecycle_request(
                json!({"type": "workspace.recovery.inspect.request", "workspaceId": id.as_str()}),
                "workspace.recovery.inspect.response",
            )
            .await?;
        if response.state.id() != id {
            return Err(DirectoryError::Incomplete);
        }
        Ok(response.state)
    }

    /// Restore the exact archived registry entry on its owner.
    ///
    /// # Errors
    /// The daemon rejected or did not acknowledge recovery.
    pub async fn restore_workspace(&self, id: &WorkspaceId) -> Result<(), DirectoryError> {
        let response: Restored = self
            .lifecycle_request(
                json!({"type": "workspace.recovery.restore.request", "workspaceId": id.as_str()}),
                "workspace.recovery.restore.response",
            )
            .await?;
        if response.workspace_id != *id {
            return Err(DirectoryError::Incomplete);
        }
        super::required(response.accepted.then_some(()), response.error)
    }

    async fn lifecycle_request<T: DeserializeOwned>(
        &self,
        message: Value,
        response: &str,
    ) -> Result<T, DirectoryError> {
        let reply = self
            .client
            .request_on(self.generation, message, response)
            .await?;
        Ok(serde_json::from_value::<super::wire::Response<T>>(reply)?.payload)
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CheckoutStatus {
    cwd: String,
    is_dirty: Option<bool>,
    ahead_of_origin: Option<u64>,
    error: Option<StatusError>,
}

#[derive(Deserialize)]
struct StatusError {
    message: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ArchiveReply {
    workspace_id: WorkspaceId,
    archived_at: Option<String>,
    error: Option<String>,
    #[serde(default)]
    canceled: bool,
}

#[derive(Deserialize)]
struct Inspected {
    state: Recovery,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Restored {
    workspace_id: WorkspaceId,
    accepted: bool,
    error: Option<String>,
}
