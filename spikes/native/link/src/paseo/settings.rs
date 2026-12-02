//! Settings RPCs on an authenticated Paseo host. Project and device-local
//! preferences have different owners and do not travel through this module.

use std::collections::BTreeMap;

use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json};

use super::transport::{PaseoClient, PaseoError, PaseoGeneration};

mod models;
#[cfg(test)]
mod tests;
pub use models::{AgentProfile, Provider, ProviderChoice, ProviderStatus};

/// Failure reading or applying settings on the selected host.
#[derive(Debug, thiserror::Error)]
pub enum SettingsError {
    /// The authenticated transport refused or lost the request.
    #[error(transparent)]
    Transport(#[from] PaseoError),
    /// The daemon returned a response that cannot be displayed safely.
    #[error("The selected host returned an unsupported settings response.")]
    Decode(#[source] serde_json::Error),
    /// The server's current value differs from the attempted write.
    #[error("The host did not apply this change. Reload the settings and try again.")]
    Unconfirmed,
    /// A list replacement would modify a profile that changed since opening the editor.
    #[error("This profile changed on the host. Reload the settings before editing it.")]
    ProfileChanged,
    /// A profile name needs at least one non-whitespace character.
    #[error("Enter a profile name.")]
    EmptyProfileName,
}

/// Host switches this page can patch independently.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostSwitch {
    /// Inject Paseo's MCP tools into new agents.
    InjectTools,
    /// Archive a workspace after its pull request merges.
    AutoArchiveAfterMerge,
    /// Include supported agent hooks in terminal launches.
    TerminalAgentHooks,
    /// Free idle agent runtimes, retaining their records.
    IdleRuntimeCleanup,
    /// Recover supported interrupted runs when the daemon starts.
    ResumeOnStartup,
}

impl HostSwitch {
    fn patch(self, enabled: bool) -> Value {
        match self {
            Self::InjectTools => json!({ "mcp": { "injectIntoAgents": enabled } }),
            Self::AutoArchiveAfterMerge => json!({ "autoArchiveAfterMerge": enabled }),
            Self::TerminalAgentHooks => json!({ "enableTerminalAgentHooks": enabled }),
            Self::IdleRuntimeCleanup => json!({ "idleRuntimeCleanup": enabled }),
            Self::ResumeOnStartup => json!({ "resumeOnStartup": enabled }),
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct McpConfig {
    inject_into_agents: bool,
}

#[derive(Deserialize)]
struct ProviderConfig {
    enabled: Option<bool>,
}

/// Host configuration projection. Deserialization ignores unrelated configuration
/// so credentials or portions owned by another screen never enter view state.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HostSettings {
    mcp: McpConfig,
    #[serde(default)]
    auto_archive_after_merge: bool,
    #[serde(default)]
    enable_terminal_agent_hooks: bool,
    idle_runtime_cleanup: Option<bool>,
    resume_on_startup: Option<bool>,
    #[serde(default)]
    providers: BTreeMap<String, ProviderConfig>,
    #[serde(default)]
    agent_profiles: Vec<AgentProfile>,
}

impl std::fmt::Debug for HostSettings {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("HostSettings")
            .finish_non_exhaustive()
    }
}

impl HostSettings {
    /// The effective value. A host can omit features it does not expose.
    #[must_use]
    pub const fn enabled(&self, setting: HostSwitch) -> Option<bool> {
        match setting {
            HostSwitch::InjectTools => Some(self.mcp.inject_into_agents),
            HostSwitch::AutoArchiveAfterMerge => Some(self.auto_archive_after_merge),
            HostSwitch::TerminalAgentHooks => Some(self.enable_terminal_agent_hooks),
            HostSwitch::IdleRuntimeCleanup => self.idle_runtime_cleanup,
            HostSwitch::ResumeOnStartup => self.resume_on_startup,
        }
    }

    /// An explicit host override takes precedence over a cached catalog entry.
    #[must_use]
    pub fn provider_enabled(&self, provider: &Provider) -> bool {
        self.provider_override(&provider.provider)
            .unwrap_or(provider.enabled)
    }

    fn provider_override(&self, provider: &str) -> Option<bool> {
        self.providers
            .get(provider)
            .and_then(|config| config.enabled)
    }

    /// The selected host's launch profiles, in daemon order.
    #[must_use]
    pub fn profiles(&self) -> &[AgentProfile] {
        &self.agent_profiles
    }
}

#[derive(Deserialize)]
struct Envelope<T> {
    payload: T,
}

#[derive(Deserialize)]
struct ConfigResponse {
    config: HostSettings,
}

#[derive(Deserialize)]
struct ProvidersResponse {
    entries: Vec<Provider>,
}

#[derive(Deserialize)]
struct RefreshResponse {
    acknowledged: bool,
}

async fn request<T: DeserializeOwned>(
    client: &PaseoClient,
    generation: PaseoGeneration,
    message: Value,
    response_type: &str,
) -> Result<T, SettingsError> {
    let message = client
        .request_on(generation, message, response_type)
        .await?;
    let envelope: Envelope<T> = serde_json::from_value(message).map_err(SettingsError::Decode)?;
    Ok(envelope.payload)
}

/// Read only the settings supported here, including the host's agent profiles.
///
/// # Errors
/// The host must accept the read and return a valid configuration.
pub async fn read(
    client: &PaseoClient,
    generation: PaseoGeneration,
) -> Result<HostSettings, SettingsError> {
    let reply: ConfigResponse = request(
        client,
        generation,
        json!({ "type": "get_daemon_config_request" }),
        "get_daemon_config_response",
    )
    .await?;
    Ok(reply.config)
}

/// Read the provider catalog. Settings passes no cwd because its scope is the
/// host. An agent composer can pass the workspace path on that same daemon.
///
/// # Errors
/// The host must accept the read and return the full snapshot requested.
pub async fn providers(
    client: &PaseoClient,
    generation: PaseoGeneration,
    cwd: Option<&str>,
) -> Result<Vec<Provider>, SettingsError> {
    let message = if let Some(cwd) = cwd {
        json!({ "type": "get_providers_snapshot_request", "cwd": cwd })
    } else {
        json!({ "type": "get_providers_snapshot_request" })
    };
    let reply: ProvidersResponse = request(
        client,
        generation,
        message,
        "get_providers_snapshot_response",
    )
    .await?;
    Ok(reply.entries)
}

/// Ask the selected daemon to re-probe its host-wide provider catalog.
///
/// # Errors
/// The selected connection must survive until the daemon acknowledges the probe.
pub async fn refresh_providers(
    client: &PaseoClient,
    generation: PaseoGeneration,
) -> Result<(), SettingsError> {
    let reply: RefreshResponse = request(
        client,
        generation,
        json!({ "type": "refresh_providers_snapshot_request" }),
        "refresh_providers_snapshot_response",
    )
    .await?;
    if reply.acknowledged {
        Ok(())
    } else {
        Err(SettingsError::Unconfirmed)
    }
}

async fn patch(
    client: &PaseoClient,
    generation: PaseoGeneration,
    config: Value,
) -> Result<HostSettings, SettingsError> {
    let reply: ConfigResponse = request(
        client,
        generation,
        json!({ "type": "set_daemon_config_request", "config": config }),
        "set_daemon_config_response",
    )
    .await?;
    Ok(reply.config)
}

/// Save one daemon setting; unrelated host settings stay outside the patch.
///
/// # Errors
/// Returns a refusal if the host cannot confirm the requested value.
pub async fn set_switch(
    client: &PaseoClient,
    generation: PaseoGeneration,
    setting: HostSwitch,
    enabled: bool,
) -> Result<HostSettings, SettingsError> {
    let settings = patch(client, generation, setting.patch(enabled)).await?;
    if settings.enabled(setting) != Some(enabled) {
        return Err(SettingsError::Unconfirmed);
    }
    Ok(settings)
}

/// Save one provider's enabled override; daemon-side merging retains other fields.
///
/// # Errors
/// Returns a refusal if the host cannot confirm the requested provider override.
pub async fn set_provider_enabled(
    client: &PaseoClient,
    generation: PaseoGeneration,
    provider: &str,
    enabled: bool,
) -> Result<HostSettings, SettingsError> {
    let change = json!({ "providers": { (provider): { "enabled": enabled } } });
    let settings = patch(client, generation, change).await?;
    if settings.provider_override(provider) != Some(enabled) {
        return Err(SettingsError::Unconfirmed);
    }
    Ok(settings)
}

/// Rename a profile using the latest confirmed host list. The daemon API
/// replaces the list in one operation and has no per-profile compare-and-swap.
///
/// # Errors
/// A missing or concurrently renamed profile is refused before the patch.
/// Connection and daemon refusals also propagate to the caller.
pub async fn rename_profile(
    client: &PaseoClient,
    generation: PaseoGeneration,
    id: &str,
    original_name: &str,
    name: &str,
) -> Result<HostSettings, SettingsError> {
    let name = name.trim();
    if name.is_empty() {
        return Err(SettingsError::EmptyProfileName);
    }
    let current = read(client, generation).await?;
    let mut profiles = current.agent_profiles;
    let profile = profiles
        .iter_mut()
        .find(|profile| profile.id == id && profile.name == original_name)
        .ok_or(SettingsError::ProfileChanged)?;
    name.clone_into(&mut profile.name);
    let settings = patch(client, generation, json!({ "agentProfiles": profiles })).await?;
    if !settings
        .profiles()
        .iter()
        .any(|profile| profile.id == id && profile.name == name)
    {
        return Err(SettingsError::Unconfirmed);
    }
    Ok(settings)
}
