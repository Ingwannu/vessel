//! Existing-workspace agent launches on Paseo's durable creation receipt API.
//! The selected websocket generation owns each read or write. Wire JSON is
//! encoded here, and only daemon-confirmed resource IDs leave this boundary.

mod catalog;
mod wire;

pub use catalog::{LaunchCatalog, LaunchMode, LaunchPreset, ModeChoice, PresetKey, launch_catalog};

use serde::Deserialize;
use thiserror::Error;
use uuid::Uuid;

use super::{DirectoryPath, ProjectId, WorkspaceId};
use crate::paseo::transport::{PaseoClient, PaseoError, PaseoGeneration};

const TITLE_LIMIT: usize = 200;

/// Workspace identity and its exact host-native checkout at submission.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct LaunchWorkspace {
    /// Current project in the originating host's registry.
    pub project: ProjectId,
    /// Workspace to which the daemon must attach the agent.
    pub workspace: WorkspaceId,
    /// Working directory from the selected workspace descriptor.
    pub directory: DirectoryPath,
}

/// Identity in the daemon's confirmed agent snapshot.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(try_from = "String")]
pub struct CreatedAgent(String);

impl CreatedAgent {
    /// Identity for native navigation and existing-agent actions.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for CreatedAgent {
    type Error = &'static str;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        if value.trim().is_empty() || value.contains('\0') {
            return Err("invalid agent ID");
        }
        Ok(Self(value))
    }
}

/// One immutable intent, including the durable key for user-initiated recovery.
/// Debug output omits the submitted text and profile options.
pub struct AgentCreation {
    workspace: LaunchWorkspace,
    key: Uuid,
    options: catalog::LaunchOptions,
    title: Option<String>,
    prompt: Option<String>,
}

impl std::fmt::Debug for AgentCreation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AgentCreation").finish_non_exhaustive()
    }
}

impl AgentCreation {
    /// Freeze the selected host's preset and mode for one creation attempt.
    ///
    /// # Errors
    /// The title or mode is invalid for the selected preset.
    pub fn prepare(
        workspace: LaunchWorkspace,
        preset: &LaunchPreset,
        mode: &ModeChoice,
        title: &str,
        prompt: String,
    ) -> Result<Self, CreationError> {
        let title = title.trim();
        if title.encode_utf16().count() > TITLE_LIMIT {
            return Err(CreationError::TitleTooLong);
        }
        let options = preset.config(mode).ok_or(CreationError::UnavailableMode)?;
        Ok(Self {
            workspace,
            key: Uuid::new_v4(),
            options,
            title: (!title.is_empty()).then(|| title.to_owned()),
            prompt: (!prompt.trim().is_empty()).then_some(prompt),
        })
    }

    /// Submit the same frozen intent and never synthesize an agent ID on error.
    ///
    /// # Errors
    /// Transport or response decoding failed, possibly after daemon admission.
    pub async fn submit(
        &self,
        client: &PaseoClient,
        generation: PaseoGeneration,
    ) -> Result<CreationStatus, CreationError> {
        wire::submit(self, client, generation).await
    }

    /// Read the daemon receipt following a lost acknowledgement, without a write.
    ///
    /// # Errors
    /// The receipt could not be read or its scope did not match the intent.
    pub async fn check(
        &self,
        client: &PaseoClient,
        generation: PaseoGeneration,
    ) -> Result<CreationStatus, CreationError> {
        wire::check(self, client, generation).await
    }
}

/// Daemon receipt state, independent of whether the caller still has focus.
#[derive(Debug)]
pub enum CreationStatus {
    /// No durable receipt was visible on this daemon.
    Absent,
    /// The daemon is still processing this key.
    Pending,
    /// An agent was created under the exact workspace and ID.
    Created(CreatedAgent),
    /// The daemon confirmed an agent but reported a problem with its first prompt.
    Partial {
        /// Verified identity of the created agent.
        agent: CreatedAgent,
        /// The daemon's error for this creation attempt.
        reason: String,
    },
    /// The daemon reported that no agent was committed by this attempt.
    Failed(String),
    /// The daemon could not confirm the outcome.
    Unknown(String),
}

/// Invalid local draft, transport failure, or a mismatched creation receipt.
#[derive(Debug, Error)]
pub enum CreationError {
    /// The selected provider does not advertise the requested mode.
    #[error("Choose an available mode for this provider.")]
    UnavailableMode,
    /// The daemon uses the same UTF-16 limit as the TS form.
    #[error("Use an agent name of at most 200 characters.")]
    TitleTooLong,
    /// The request could not complete through the selected client.
    #[error(transparent)]
    Transport(#[from] PaseoError),
    /// The peer returned an unsupported receipt shape.
    #[error("The host returned an unreadable agent creation receipt.")]
    Decode(#[from] serde_json::Error),
    /// The receipt failed identity and workspace checks.
    #[error("The host returned an agent creation receipt for a different selection.")]
    MismatchedReceipt,
    /// The peer could not report the creation status.
    #[error("{0}")]
    StatusUnavailable(String),
}

impl CreationError {
    /// Whether a failed submission must be reconciled under the same key.
    #[must_use]
    pub fn outcome_unknown(&self) -> bool {
        match self {
            Self::Decode(_) | Self::MismatchedReceipt | Self::StatusUnavailable(_) => true,
            Self::Transport(error) => matches!(
                error,
                PaseoError::OutcomeUnknown | PaseoError::RequestTimeout | PaseoError::Protocol
            ),
            Self::UnavailableMode | Self::TitleTooLong => false,
        }
    }
}
