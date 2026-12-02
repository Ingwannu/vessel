//! The daemon's dedicated entry operations, bound to one workspace and lease.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use vessel_proto::workspace::RelPath;

use super::{
    FilesError, WorkspaceDirectory, daemon_error, payload, unchanged_by_trim, wire,
    write_outcome_unknown,
};
use crate::paseo::transport::{PaseoClient, PaseoConnection, PaseoError, PaseoGeneration};

/// The empty entry requested from the daemon.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum NewEntryKind {
    /// An empty regular file.
    File,
    /// An empty directory.
    Directory,
}

/// A file or directory change available in the selected workspace.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EntryMutation {
    /// Create an empty entry in the given folder.
    Create {
        /// Workspace-relative directory, or the workspace root.
        parent: RelPath,
        /// One child name.
        name: String,
        /// Entry kind to create.
        kind: NewEntryKind,
    },
    /// Rename an entry in its existing parent directory.
    Rename {
        /// Workspace-relative entry to rename.
        path: RelPath,
        /// New basename in the same directory.
        name: String,
    },
    /// Delete an entry. The daemon removes directories recursively.
    Delete {
        /// Workspace-relative entry to delete.
        path: RelPath,
    },
}

/// The exact confirmed effect to apply to the explorer.
#[derive(Debug, PartialEq, Eq)]
pub enum EntryChange {
    /// The created entry.
    Created(RelPath),
    /// The renamed entry.
    Renamed {
        /// Its old path.
        from: RelPath,
        /// Its new path.
        to: RelPath,
    },
    /// The removed entry.
    Deleted(RelPath),
}

/// A redacted failure from an entry operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum MutationError {
    /// Entry operations were not negotiated on this connection.
    #[error("This daemon does not offer workspace entry operations.")]
    Unsupported,
    /// A name cannot be represented as an exact single child.
    #[error("Enter one valid file or folder name.")]
    InvalidName,
    /// The daemon rejected a collision.
    #[error("An entry with that name already exists.")]
    Exists,
    /// The daemon rejected a change without a safe, specific explanation.
    #[error("The daemon refused the file or folder change.")]
    Refused,
    /// No trustworthy acknowledgement arrived, so the edit might have landed.
    #[error("The daemon did not confirm the change. Check the refreshed tree before trying again.")]
    Unconfirmed,
    /// A known transport, scope or filesystem refusal.
    #[error(transparent)]
    Files(#[from] FilesError),
}

impl WorkspaceDirectory {
    /// Change an entry through the selected daemon's advertised Files API.
    ///
    /// # Errors
    /// Returns a known refusal or an unconfirmed outcome. Never replays a request.
    pub async fn mutate_entry(
        &self,
        client: &PaseoClient,
        generation: PaseoGeneration,
        mutation: &EntryMutation,
    ) -> Result<EntryChange, MutationError> {
        let supports_entry_ops = {
            let connection = client.connection();
            let state = connection.borrow();
            let PaseoConnection::Connected {
                generation: current,
                server,
            } = &*state
            else {
                return Err(transport_error(PaseoError::StaleGeneration));
            };
            if *current != generation {
                return Err(transport_error(PaseoError::StaleGeneration));
            }
            server.features.fs_entry_ops
        };
        if !supports_entry_ops {
            return Err(MutationError::Unsupported);
        }
        let request = self.entry_request(mutation)?;
        let response = client
            .request_on(generation, request.message, request.response_type)
            .await
            .map_err(transport_error)?;
        let reply = payload(response).map_err(|_invalid| MutationError::Unconfirmed)?;
        self.entry_result(request.change, reply)
    }

    fn entry_request(&self, mutation: &EntryMutation) -> Result<Request, MutationError> {
        let (message, response_type, change) = match mutation {
            EntryMutation::Create { parent, name, kind } => {
                self.check_source(parent, true)?;
                let target = self.entry_child(parent, name)?;
                (
                    json!({
                        "type": "fs.entry.create.request", "cwd": self.0,
                        "parentPath": wire::path(parent), "name": name, "kind": kind,
                    }),
                    "fs.entry.create.response",
                    EntryChange::Created(target),
                )
            }
            EntryMutation::Rename { path, name } => {
                self.check_source(path, false)?;
                let parent = path.parent().ok_or(FilesError::OutsideWorkspace)?;
                let target = self.entry_child(&parent, name)?;
                (
                    json!({
                        "type": "fs.entry.rename.request", "cwd": self.0,
                        "path": wire::path(path), "name": name,
                    }),
                    "fs.entry.rename.response",
                    EntryChange::Renamed {
                        from: path.clone(),
                        to: target,
                    },
                )
            }
            EntryMutation::Delete { path } => {
                self.check_source(path, false)?;
                (
                    json!({
                        "type": "fs.entry.delete.request", "cwd": self.0, "path": wire::path(path),
                    }),
                    "fs.entry.delete.response",
                    EntryChange::Deleted(path.clone()),
                )
            }
        };
        Ok(Request {
            message,
            response_type,
            change,
        })
    }

    fn check_source(&self, path: &RelPath, root_allowed: bool) -> Result<(), FilesError> {
        if !root_allowed && path.is_root() {
            return Err(FilesError::OutsideWorkspace);
        }
        if !self.addressable(path) {
            return Err(FilesError::InvalidPath);
        }
        Ok(())
    }

    fn entry_child(&self, parent: &RelPath, name: &str) -> Result<RelPath, MutationError> {
        if name.is_empty() || !unchanged_by_trim(name) {
            return Err(MutationError::InvalidName);
        }
        let path = parent
            .child(name)
            .map_err(|_invalid| MutationError::InvalidName)?;
        if !self.addressable(&path) || (!self.0.starts_with('/') && name.ends_with('.')) {
            return Err(MutationError::InvalidName);
        }
        Ok(path)
    }

    fn entry_result(
        &self,
        change: EntryChange,
        reply: Reply,
    ) -> Result<EntryChange, MutationError> {
        if reply.cwd != self.0 {
            return Err(MutationError::Unconfirmed);
        }
        let (expected_source, expected_target, source, target) = match &change {
            EntryChange::Created(path) => (
                path.parent().ok_or(MutationError::Unconfirmed)?,
                Some(path),
                reply.parent_path,
                reply.path,
            ),
            EntryChange::Renamed { from, to } => {
                (from.clone(), Some(to), reply.path, reply.renamed_path)
            }
            EntryChange::Deleted(path) => (path.clone(), None, reply.path, None),
        };
        if source.as_deref() != Some(wire::path(&expected_source)) {
            return Err(MutationError::Unconfirmed);
        }
        if !reply.success {
            return Err(reply
                .error
                .as_deref()
                .map_or(MutationError::Unconfirmed, refusal));
        }
        if reply.error.is_some() || target.as_deref() != expected_target.map(wire::path) {
            return Err(MutationError::Unconfirmed);
        }
        Ok(change)
    }
}

struct Request {
    message: Value,
    response_type: &'static str,
    change: EntryChange,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Reply {
    cwd: String,
    parent_path: Option<String>,
    path: Option<String>,
    renamed_path: Option<String>,
    success: bool,
    error: Option<String>,
}

fn transport_error(error: PaseoError) -> MutationError {
    if write_outcome_unknown(error) {
        MutationError::Unconfirmed
    } else {
        MutationError::Files(FilesError::Transport(error))
    }
}

fn refusal(error: &str) -> MutationError {
    if error.ends_with("\" already exists") || error.starts_with("EEXIST:") {
        return MutationError::Exists;
    }
    match error {
        "Invalid name" | "Name cannot contain path separators" => MutationError::InvalidName,
        "File or folder no longer exists" => MutationError::Files(FilesError::Missing),
        error => {
            let specific = daemon_error(error, FilesError::ReadRefused);
            if specific == FilesError::ReadRefused {
                MutationError::Refused
            } else {
                MutationError::Files(specific)
            }
        }
    }
}

#[cfg(test)]
mod tests;
