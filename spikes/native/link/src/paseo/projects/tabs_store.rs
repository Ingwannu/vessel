//! Device-local workspace bookmarks. Only authenticated host, project,
//! workspace and last agent IDs are stored. The daemon supplies every label
//! and directory again after restart.

use std::fs::{self, File};
use std::io::{self, Read as _, Write as _};
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use super::{HostId, ProjectId, WorkspaceId};

const MAX_FILE_BYTES: u64 = 262_144;
const MAX_HOSTS: usize = 24;
/// Keep navigation bounded even for a host with thousands of workspaces.
pub const MAX_TABS: usize = 24;

/// Workspace identity and last agent on its original daemon.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct TabBookmark {
    /// Project membership used to resolve the exact workspace efficiently.
    pub project: ProjectId,
    /// Durable workspace identity.
    pub workspace: WorkspaceId,
    /// Last selected agent. Restore only after validating workspace ownership.
    pub agent: Option<String>,
}

/// Retained open and archived workspace identities for one host.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
pub struct HostTabs {
    /// Visual order of open tabs.
    pub open: Vec<TabBookmark>,
    /// Workspace selected on the last persisted navigation.
    pub active: Option<WorkspaceId>,
    /// Locally known archived entries. The host verifies recovery eligibility.
    pub archived: Vec<TabBookmark>,
}

/// Device bookmarks, grouped by the daemon's authenticated identity.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(transparent)]
pub struct WorkspaceBookmarks(Vec<SavedHost>);

#[derive(Clone, Debug, Deserialize, Serialize)]
struct SavedHost {
    id: HostId,
    tabs: HostTabs,
}

impl WorkspaceBookmarks {
    /// Read the saved navigation for this host only.
    #[must_use]
    pub fn host(&self, id: &HostId) -> HostTabs {
        self.0
            .iter()
            .find(|host| &host.id == id)
            .map_or_else(HostTabs::default, |host| host.tabs.clone())
    }

    /// Replace this host's bookmarks while keeping the other hosts' records.
    pub fn remember(&mut self, id: HostId, tabs: HostTabs) {
        self.0.retain(|host| host.id != id);
        self.0.truncate(MAX_HOSTS.saturating_sub(1));
        self.0.insert(0, SavedHost { id, tabs });
    }

    fn bounded(&self) -> bool {
        self.0.len() <= MAX_HOSTS
            && self.0.iter().all(|host| {
                host.tabs.open.len() <= MAX_TABS && host.tabs.archived.len() <= MAX_TABS
            })
    }
}

/// Local file errors reported without exposing file contents.
#[derive(Debug, Error)]
pub enum WorkspaceFileError {
    /// No device preferences directory was available.
    #[error("Device preferences directory is unavailable")]
    NoLocation,
    /// Local read or write failed.
    #[error("Workspace tabs could not be stored on this device")]
    Io(#[from] io::Error),
    /// Existing file was invalid, so this launch leaves it intact.
    #[error("Saved workspace tabs could not be read")]
    Decode(#[from] serde_json::Error),
    /// The bookmark store exceeded its input or output budget.
    #[error("Saved workspace tabs exceeded the device limit")]
    TooLarge,
}

/// Device preference path used by the single desktop writer.
#[derive(Clone, Debug)]
pub struct WorkspaceFile(PathBuf);

impl WorkspaceFile {
    /// Resolve the private file next to the existing app preferences.
    ///
    /// # Errors
    /// This app has no local preferences directory.
    pub fn locate() -> Result<Self, WorkspaceFileError> {
        let root =
            crate::nodes::config_dir().map_err(|_unavailable| WorkspaceFileError::NoLocation)?;
        Ok(Self(root.join("vessel").join("paseo-workspace-tabs.json")))
    }

    /// Read a bounded snapshot. A missing file means a new device profile.
    ///
    /// # Errors
    /// The existing file is unreadable, invalid, or oversized.
    pub fn load(&self) -> Result<WorkspaceBookmarks, WorkspaceFileError> {
        let file = match File::open(&self.0) {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Ok(WorkspaceBookmarks::default());
            }
            Err(error) => return Err(error.into()),
        };
        let mut bytes = Vec::new();
        let count = file.take(MAX_FILE_BYTES).read_to_end(&mut bytes)?;
        if u64::try_from(count).map_or(true, |size| size >= MAX_FILE_BYTES) {
            return Err(WorkspaceFileError::TooLarge);
        }
        let data: WorkspaceBookmarks = serde_json::from_slice(&bytes)?;
        if !data.bounded() {
            return Err(WorkspaceFileError::TooLarge);
        }
        Ok(data)
    }

    /// Replace this device snapshot atomically with a private temporary file.
    ///
    /// # Errors
    /// The complete file could not be committed or exceeded the size budget.
    pub fn save(&self, snapshot: &WorkspaceBookmarks) -> Result<(), WorkspaceFileError> {
        let bytes = serde_json::to_vec(snapshot)?;
        if u64::try_from(bytes.len()).map_or(true, |size| size >= MAX_FILE_BYTES)
            || !snapshot.bounded()
        {
            return Err(WorkspaceFileError::TooLarge);
        }
        if let Some(parent) = self.0.parent() {
            crate::prefs::private_dir(parent)?;
        }
        let temporary = self
            .0
            .with_extension(format!("{}.tmp", uuid::Uuid::new_v4()));
        let result = crate::prefs::new_private_file(&temporary)
            .and_then(|mut file| file.write_all(&bytes))
            .and_then(|()| fs::rename(&temporary, &self.0));
        if result.is_err() {
            drop(fs::remove_file(&temporary));
        }
        result.map_err(WorkspaceFileError::from)
    }
}
