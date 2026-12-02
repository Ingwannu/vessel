//! Correlated app-local store operations. These requests have no node target.

use std::path::PathBuf;

use vessel_app_view::devices::Ticket;
use vessel_app_view::prefs::Preferences;

/// A store operation explicitly requested by the person.
pub enum Action {
    /// Read the chosen Paseo settings export.
    Import(PathBuf),
    /// Replace the app's settings with its defaults.
    Restore,
}

impl std::fmt::Debug for Action {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // A chosen path can identify the person or their projects.
        f.write_str(match self {
            Self::Import(_) => "Import",
            Self::Restore => "Restore",
        })
    }
}

/// An app-local store command.
#[derive(Debug)]
pub struct Ask {
    /// Identity of the pending operation.
    pub ticket: Ticket,
    /// Intent confirmed in Settings.
    pub action: Action,
}

impl Ask {
    /// Settle an operation that cannot reach native storage.
    #[must_use]
    pub const fn unavailable(&self) -> Answer {
        Answer {
            ticket: self.ticket,
            result: Err(Problem::Unavailable),
        }
    }
}

/// The distinct localized recovery messages. Never carry file contents.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Problem {
    /// There is no usable local store or the link did not take the request.
    Unavailable,
    /// The selected file could not be opened or read.
    ReadImport,
    /// The selected file was not a supported settings document.
    InvalidImport,
    /// The current native document could not be safely read.
    ReadCurrent,
    /// The update could not be written.
    Write,
}

/// A successful value is the preferences committed to disk.
#[derive(Debug)]
pub struct Answer {
    /// The request that settled.
    pub ticket: Ticket,
    /// Committed settings or a safe failure classification.
    pub result: Result<Box<Preferences>, Problem>,
}
