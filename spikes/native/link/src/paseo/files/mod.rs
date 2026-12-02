//! Workspace Files RPCs on one authenticated Paseo host and generation.

mod entries;
mod wire;

pub use entries::{EntryChange, EntryMutation, MutationError, NewEntryKind};

use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use vessel_proto::workspace::{DirEntry, DirListing, EntryKind, RelPath};

use super::transport::{PaseoClient, PaseoError, PaseoGeneration};
use wire::{Directory, Explorer, File, Kind, Mode, Write, WriteResult};

/// Paseo's desktop editor and the JSON preview share this bound.
pub const MAX_TEXT_BYTES: usize = 1024 * 1024;
const MAX_DIRECTORY_ENTRIES: usize = 5_000;

/// A selected daemon workspace's exact absolute directory.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct WorkspaceDirectory(String);

impl WorkspaceDirectory {
    /// Bind the directory from the daemon's workspace descriptor.
    ///
    /// # Errors
    /// Refuses relative or whitespace-altered paths so the daemon cannot
    /// interpret the selection relative to another directory.
    pub fn new(cwd: String) -> Result<Self, FilesError> {
        let bytes = cwd.as_bytes();
        let absolute = cwd.starts_with('/')
            || cwd.starts_with(r"\\")
            || matches!(bytes, [drive, b':', b'/' | b'\\', ..] if drive.is_ascii_alphabetic());
        if !absolute || !unchanged_by_trim(&cwd) || cwd.contains('\0') {
            return Err(FilesError::InvalidWorkspace);
        }
        Ok(Self(cwd))
    }
}

/// A daemon revision belongs to the directory and file that supplied it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Revision {
    directory: WorkspaceDirectory,
    path: RelPath,
    modified_at: String,
    token: String,
}

/// One bounded Source preview.
#[derive(PartialEq, Eq)]
pub enum Preview {
    /// Complete UTF-8 content and its save precondition.
    Text {
        /// Original UTF-8 source.
        text: String,
        /// The daemon's precondition for the complete source.
        revision: Revision,
    },
    /// The daemon classified the file as binary or an image.
    Binary,
}

impl std::fmt::Debug for Preview {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Text { .. } => "Preview::Text(<opaque>)",
            Self::Binary => "Preview::Binary",
        })
    }
}

/// Failures that can reach the file panel without exposing a wire payload.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum FilesError {
    /// The selected workspace did not provide an absolute directory.
    #[error("The daemon did not provide an absolute workspace directory.")]
    InvalidWorkspace,
    /// The reply did not match the request or its required metadata.
    #[error("The daemon returned an invalid Files response.")]
    InvalidResponse,
    /// The daemon would interpret the requested path as an alias.
    #[error("This path cannot be addressed unambiguously by the daemon.")]
    InvalidPath,
    /// The daemon or client rejected a path outside the selected workspace.
    #[error("The file is outside the selected workspace.")]
    OutsideWorkspace,
    /// The entry could not be found.
    #[error("The file or folder is missing.")]
    Missing,
    /// The daemon filesystem denied access.
    #[error("The daemon denied access to this file or folder.")]
    PermissionDenied,
    /// The source exceeded the preview or write budget.
    #[error("Files larger than 1 MiB cannot be opened in Source.")]
    TooLarge,
    /// The daemon refused a read with no more specific public reason.
    #[error("The daemon refused to read this file or folder.")]
    ReadRefused,
    /// The daemon refused a write with no more specific public reason.
    #[error("The daemon refused the save.")]
    WriteRefused,
    /// The original guarded disk revision is no longer current.
    #[error("The file changed on disk. Reload it before saving.")]
    Conflict,
    /// The read was interrupted or its task stopped.
    #[error("The daemon did not answer the Files request.")]
    Unavailable,
    /// The write may have landed without a usable receipt.
    #[error("The daemon did not confirm the save. Check the file on disk.")]
    SaveUnconfirmed,
    /// The selected transport refused or could not deliver the request.
    #[error(transparent)]
    Transport(#[from] PaseoError),
}

impl WorkspaceDirectory {
    /// List the root or a child folder through the current workspace's host.
    ///
    /// # Errors
    /// Returns a Files error on a daemon refusal or an invalid response.
    pub async fn list(
        &self,
        client: &PaseoClient,
        generation: PaseoGeneration,
        path: &RelPath,
    ) -> Result<DirListing, FilesError> {
        let payload = self.explore(client, generation, path, Mode::List).await?;
        self.parse_listing(path, payload.directory.ok_or(FilesError::InvalidResponse)?)
    }

    /// Read a complete, bounded Source preview of a relative file.
    ///
    /// # Errors
    /// Returns a Files error on a daemon refusal or an invalid response.
    pub async fn read(
        &self,
        client: &PaseoClient,
        generation: PaseoGeneration,
        path: &RelPath,
    ) -> Result<Preview, FilesError> {
        if path.is_root() {
            return Err(FilesError::ReadRefused);
        }
        let payload = self.explore(client, generation, path, Mode::File).await?;
        let file = payload.file.ok_or(FilesError::InvalidResponse)?;
        self.preview(path, file)
    }

    /// Save only if the exact revision read for this workspace and path remains current.
    ///
    /// # Errors
    /// Reports conflict, a daemon refusal, or an unconfirmed write. A lost
    /// acknowledgement can leave the write applied, so callers own recovery.
    pub async fn save(
        &self,
        client: &PaseoClient,
        generation: PaseoGeneration,
        path: &RelPath,
        revision: &Revision,
        text: &str,
    ) -> Result<Revision, FilesError> {
        if text.len() > MAX_TEXT_BYTES {
            return Err(FilesError::TooLarge);
        }
        let message = self.write_message(path, revision, text)?;
        let reply = client
            .request_on(generation, message, "fs.file.write.response")
            .await
            .map_err(write_transport_error)?;
        let result: Write = payload(reply).map_err(|_invalid| FilesError::SaveUnconfirmed)?;
        match result.result {
            WriteResult::Written {
                modified_at,
                size,
                revision,
            } => {
                if u64::try_from(text.len()).ok() != Some(size) {
                    return Err(FilesError::SaveUnconfirmed);
                }
                self.revision(path, modified_at, revision)
                    .map_err(|_invalid| FilesError::SaveUnconfirmed)
            }
            WriteResult::Conflict => Err(FilesError::Conflict),
            WriteResult::Error { error } => Err(daemon_error(&error, FilesError::WriteRefused)),
        }
    }

    async fn explore(
        &self,
        client: &PaseoClient,
        generation: PaseoGeneration,
        path: &RelPath,
        mode: Mode,
    ) -> Result<Explorer, FilesError> {
        if !self.addressable(path) {
            return Err(FilesError::InvalidPath);
        }
        let mut message = json!({
            "type": "file_explorer_request", "cwd": self.0, "path": wire::path(path), "mode": mode,
        });
        // Without acceptBinary the string response carries both text and its CAS
        // token. This lane needs no file-transfer subscription.
        if mode == Mode::File
            && let Some(fields) = message.as_object_mut()
        {
            let _previous = fields.insert("maxBytes".to_owned(), json!(MAX_TEXT_BYTES));
        }
        let reply = client
            .request_on(generation, message, "file_explorer_response")
            .await?;
        let result: Explorer = payload(reply)?;
        if result.cwd != self.0 || result.path != wire::path(path) || result.mode != mode {
            return Err(FilesError::InvalidResponse);
        }
        if let Some(error) = result.error {
            return Err(daemon_error(&error, FilesError::ReadRefused));
        }
        Ok(result)
    }

    fn preview(&self, path: &RelPath, file: File) -> Result<Preview, FilesError> {
        if file.path != wire::path(path) {
            return Err(FilesError::InvalidResponse);
        }
        if usize::try_from(file.size).map_or(true, |size| size > MAX_TEXT_BYTES) {
            return Err(FilesError::TooLarge);
        }
        if file.kind != Kind::Text {
            return Ok(Preview::Binary);
        }
        let text = file.content.ok_or(FilesError::InvalidResponse)?;
        if file.encoding != "utf-8" || u64::try_from(text.len()).ok() != Some(file.size) {
            return Err(FilesError::InvalidResponse);
        }
        Ok(Preview::Text {
            text,
            revision: self.revision(path, file.modified_at, file.revision)?,
        })
    }

    fn revision(
        &self,
        path: &RelPath,
        modified_at: String,
        token: Option<String>,
    ) -> Result<Revision, FilesError> {
        let token = token
            .filter(|token| !token.is_empty())
            .ok_or(FilesError::InvalidResponse)?;
        if modified_at.is_empty() {
            return Err(FilesError::InvalidResponse);
        }
        Ok(Revision {
            directory: self.clone(),
            path: path.clone(),
            modified_at,
            token,
        })
    }

    fn write_message(
        &self,
        path: &RelPath,
        revision: &Revision,
        text: &str,
    ) -> Result<Value, FilesError> {
        if !self.addressable(path) {
            return Err(FilesError::InvalidPath);
        }
        if path.is_root() || revision.directory != *self || revision.path != *path {
            return Err(FilesError::OutsideWorkspace);
        }
        Ok(json!({
            "type": "fs.file.write.request",
            "cwd": self.0,
            "path": path.as_str(),
            "content": text,
            "expectedModifiedAt": revision.modified_at,
            "expectedRevision": revision.token,
        }))
    }

    // Paseo trims whole paths and expands a leading home alias before its
    // containment check. Reject spelling changes even if they stay in scope.
    fn addressable(&self, path: &RelPath) -> bool {
        let path = path.as_str();
        unchanged_by_trim(path)
            && path != "~"
            && !path.starts_with("~/")
            && (self.0.starts_with('/') || !path.contains(':'))
    }

    fn parse_listing(
        &self,
        path: &RelPath,
        directory: Directory,
    ) -> Result<DirListing, FilesError> {
        if directory.path != wire::path(path) {
            return Err(FilesError::InvalidResponse);
        }
        let mut entries = Vec::new();
        for entry in directory.entries {
            let Ok(child) = path.child(&entry.name) else {
                // The existing native tree excludes reserved names such as .git.
                continue;
            };
            if !self.addressable(&child) {
                continue;
            }
            if child.is_root() || child.as_str() != entry.path {
                return Err(FilesError::InvalidResponse);
            }
            if entries.len() == MAX_DIRECTORY_ENTRIES {
                return Ok(DirListing {
                    entries,
                    more: true,
                });
            }
            let (kind, size) = match entry.kind {
                wire::EntryKind::Directory => (EntryKind::Dir, None),
                wire::EntryKind::File => (EntryKind::File, Some(entry.size)),
            };
            entries.push(DirEntry {
                name: entry.name,
                kind,
                size,
                ignored: false,
            });
        }
        Ok(DirListing {
            entries,
            more: false,
        })
    }
}

fn unchanged_by_trim(value: &str) -> bool {
    value.trim_matches(|ch: char| ch.is_whitespace() || ch == '\u{feff}') == value
}

fn payload<T: DeserializeOwned>(mut response: Value) -> Result<T, FilesError> {
    let payload = response
        .get_mut("payload")
        .ok_or(FilesError::InvalidResponse)?;
    serde_json::from_value(payload.take()).map_err(|_invalid| FilesError::InvalidResponse)
}

fn write_transport_error(error: PaseoError) -> FilesError {
    if write_outcome_unknown(error) {
        FilesError::SaveUnconfirmed
    } else {
        FilesError::Transport(error)
    }
}

// These failures can occur after a write reached the daemon. Both write
// paths preserve that uncertainty so the UI cannot replay the operation.
const fn write_outcome_unknown(error: PaseoError) -> bool {
    matches!(
        error,
        PaseoError::RequestTimeout | PaseoError::OutcomeUnknown | PaseoError::Protocol
    )
}

fn daemon_error(error: &str, fallback: FilesError) -> FilesError {
    // This legacy RPC returns text, often with an absolute path in Node's
    // system error. Recognize its stable codes without displaying raw details.
    match error {
        "Access outside of workspace is not allowed" => FilesError::OutsideWorkspace,
        "File is too large to display" | "File is too large to edit" => FilesError::TooLarge,
        error if error.starts_with("ENOENT:") || error.starts_with("ENOTDIR:") => {
            FilesError::Missing
        }
        error if error.starts_with("EACCES:") || error.starts_with("EPERM:") => {
            FilesError::PermissionDenied
        }
        _ => fallback,
    }
}

#[cfg(test)]
mod tests;
