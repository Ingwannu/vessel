//! Readable provider and profile fields, with profile extensions forwarded
//! verbatim because the daemon patches profiles as a whole list.

use std::{collections::BTreeMap, fmt};

use serde::{Deserialize, Serialize};
use vessel_proto::RawJson;

/// A named launch bundle stored on a particular daemon.
#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentProfile {
    /// The daemon's stable profile ID, independent of its displayed name.
    pub id: String,
    /// User-visible profile name.
    pub name: String,
    /// The exact dynamic provider ID to use for a new agent.
    pub provider: String,
    /// Optional model override for a new agent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// Optional provider mode.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode_id: Option<String>,
    /// Optional thinking level.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thinking_option_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    system_prompt: Option<String>,
    /// Provider options or presentation fields owned by the daemon. They
    /// can contain arbitrary JSON and are carried through, without inspection.
    #[serde(flatten)]
    extensions: BTreeMap<String, RawJson>,
}

impl fmt::Debug for AgentProfile {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("AgentProfile")
            .finish_non_exhaustive()
    }
}

impl AgentProfile {
    /// The provider options to use for a launch draft, opaque to Settings.
    #[must_use]
    pub fn options(&self) -> Option<&RawJson> {
        self.extensions
            .get("options")
            .or_else(|| self.extensions.get("featureValues"))
    }

    /// Creation-only system prompt. Applying a profile to a running agent
    /// must omit it, as the daemon's profile contract requires.
    #[must_use]
    pub fn creation_system_prompt(&self) -> Option<&str> {
        self.system_prompt.as_deref()
    }
}

/// Availability from the daemon's catalog probe.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProviderStatus {
    /// The provider probe succeeded.
    Ready,
    /// The daemon is still probing the provider.
    Loading,
    /// The provider failed its probe.
    Error,
    /// The provider is not available on this host.
    Unavailable,
}

/// One advertised model or mode.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderChoice {
    /// The daemon's identifier for a launch request.
    pub id: String,
    /// Display label.
    pub label: String,
    /// Models which are informational only are not offered as choices.
    pub is_selectable: Option<bool>,
}

/// A dynamic provider advertised for the selected host or workspace.
#[derive(Debug, Deserialize)]
pub struct Provider {
    /// The daemon's provider ID, including custom providers.
    pub provider: String,
    /// Its configured label, if available.
    pub label: Option<String>,
    /// Current availability.
    pub status: ProviderStatus,
    /// Enabled state in the catalog snapshot; defaults to true on old hosts.
    #[serde(default = "enabled_by_default")]
    pub enabled: bool,
    /// Models reported by the provider.
    #[serde(default)]
    pub models: Vec<ProviderChoice>,
    /// Modes reported by the provider.
    #[serde(default)]
    pub modes: Vec<ProviderChoice>,
}

impl Provider {
    /// A custom label takes precedence over the protocol identifier.
    #[must_use]
    pub fn label(&self) -> &str {
        self.label.as_deref().unwrap_or(&self.provider)
    }
}

const fn enabled_by_default() -> bool {
    true
}
