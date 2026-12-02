//! Launch choices derive from Settings' existing typed host config and provider
//! snapshot. The form cannot send made-up provider IDs or free-form modes.

use std::sync::Arc;

use serde::Serialize;
use vessel_proto::RawJson;

use super::super::DirectoryPath;
use crate::paseo::{
    settings::{self, AgentProfile, Provider, ProviderStatus, SettingsError},
    transport::{PaseoClient, PaseoGeneration},
};

/// Identity of a daemon profile or a provider default, kept in separate namespaces.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PresetKey {
    /// A profile from the current host config.
    Profile(String),
    /// A provider from the available launch catalog.
    Provider(String),
}

/// Provider mode advertised for the selected workspace.
#[derive(Clone, Debug)]
pub struct LaunchMode {
    /// Wire identity, independent of the label.
    pub id: String,
    /// Provider-supplied display label.
    pub label: String,
}

/// A mode choice retains the difference between a preset and the provider default.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub enum ModeChoice {
    /// Keep the configured profile mode, when available.
    #[default]
    Preset,
    /// Omit the mode and allow the provider to apply its daemon default.
    ProviderDefault,
    /// Send this advertised mode ID explicitly.
    Advertised(String),
}

/// A selectable profile or provider default, scoped to the authenticated catalog.
pub struct LaunchPreset {
    /// Which launch template the person chose.
    pub key: PresetKey,
    /// Host-supplied name of the profile or provider.
    pub label: String,
    /// Effective provider display name.
    pub provider_label: String,
    /// Modes the provider currently advertises.
    pub modes: Arc<[LaunchMode]>,
    options: LaunchOptions,
}

impl std::fmt::Debug for LaunchPreset {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LaunchPreset").finish_non_exhaustive()
    }
}

impl LaunchPreset {
    /// Configured mode carried by the saved profile.
    #[must_use]
    pub fn profile_mode(&self) -> Option<&str> {
        self.options.mode_id.as_deref()
    }

    /// Configured model carried by the saved profile.
    #[must_use]
    pub fn profile_model(&self) -> Option<&str> {
        self.options.model.as_deref()
    }

    /// Prevent a retired profile mode from silently becoming a provider default.
    #[must_use]
    pub fn mode_available(&self, choice: &ModeChoice) -> bool {
        self.mode(choice)
            .is_none_or(|mode| self.modes.iter().any(|entry| entry.id == mode))
    }

    fn mode<'a>(&'a self, choice: &'a ModeChoice) -> Option<&'a str> {
        match choice {
            ModeChoice::Preset => self.profile_mode(),
            ModeChoice::ProviderDefault => None,
            ModeChoice::Advertised(mode) => Some(mode.as_str()),
        }
    }

    pub(super) fn config(&self, choice: &ModeChoice) -> Option<LaunchOptions> {
        if !self.mode_available(choice) {
            return None;
        }
        Some(LaunchOptions {
            mode_id: self.mode(choice).map(str::to_owned),
            ..self.options.clone()
        })
    }
}

/// Current launch choices for one daemon and workspace.
#[derive(Debug)]
pub struct LaunchCatalog {
    /// Configured profiles followed by the providers' own defaults.
    pub presets: Vec<LaunchPreset>,
}

/// Read the same settings and provider catalog used elsewhere by the app.
///
/// # Errors
/// The authenticated workspace connection could not load its launch choices.
pub async fn launch_catalog(
    client: &PaseoClient,
    generation: PaseoGeneration,
    cwd: &DirectoryPath,
) -> Result<LaunchCatalog, SettingsError> {
    let (config, providers) = tokio::try_join!(
        settings::read(client, generation),
        settings::providers(client, generation, Some(cwd.as_str())),
    )?;
    let available = providers.iter().filter(|provider| {
        provider.status == ProviderStatus::Ready
            && config.provider_enabled(provider)
            && !provider.provider.trim().is_empty()
    });
    let defaults = available.map(provider_preset).collect::<Vec<_>>();
    let mut presets = config
        .profiles()
        .iter()
        .filter_map(|profile| {
            let provider = defaults
                .iter()
                .find(|preset| preset.options.provider == profile.provider.trim())?;
            Some(profile_preset(profile, provider))
        })
        .collect::<Vec<_>>();
    presets.extend(defaults);
    Ok(LaunchCatalog { presets })
}

fn provider_preset(provider: &Provider) -> LaunchPreset {
    LaunchPreset {
        key: PresetKey::Provider(provider.provider.clone()),
        label: provider.label().to_owned(),
        provider_label: provider.label().to_owned(),
        modes: provider
            .modes
            .iter()
            .filter(|mode| !mode.id.is_empty() && mode.is_selectable != Some(false))
            .map(|mode| LaunchMode {
                id: mode.id.clone(),
                label: mode.label.clone(),
            })
            .collect(),
        options: LaunchOptions {
            provider: provider.provider.clone(),
            ..LaunchOptions::default()
        },
    }
}

fn profile_preset(profile: &AgentProfile, provider: &LaunchPreset) -> LaunchPreset {
    LaunchPreset {
        key: PresetKey::Profile(profile.id.clone()),
        label: profile.name.clone(),
        provider_label: provider.provider_label.clone(),
        modes: Arc::clone(&provider.modes),
        options: LaunchOptions {
            provider: provider.options.provider.clone(),
            model: nonblank(profile.model.as_deref()),
            mode_id: nonblank(profile.mode_id.as_deref()),
            thinking_option_id: nonblank(profile.thinking_option_id.as_deref()),
            provider_options: profile.options().cloned(),
            system_prompt: nonblank(profile.creation_system_prompt()),
        },
    }
}

fn nonblank(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
}

// Options are forwarded as an opaque JSON object. This owner does not decode
// provider-specific fields or substitute a local provider registry for the host.
#[derive(Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct LaunchOptions {
    provider: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    model: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    mode_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    thinking_option_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    provider_options: Option<RawJson>,
    #[serde(skip_serializing_if = "Option::is_none")]
    system_prompt: Option<String>,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{AgentProfile, ModeChoice, Provider, profile_preset, provider_preset};

    #[test]
    fn profile_launch_keeps_provider_options_and_overrides_only_the_mode() -> Result<(), String> {
        let provider: Provider = serde_json::from_value(json!({
            "provider": "custom-fixture",
            "status": "ready",
            "modes": [{ "id": "actual-mode", "label": "Actual mode" }],
        }))
        .map_err(|source| source.to_string())?;
        let profile: AgentProfile = serde_json::from_value(json!({
            "id": "fixture-profile",
            "name": "Fixture profile",
            "provider": "custom-fixture",
            "model": " fixture-model ",
            "modeId": "retired-mode",
            "thinkingOptionId": "medium",
            "options": { "fixture": ["opaque", false] },
            "systemPrompt": "Fixture instructions",
        }))
        .map_err(|source| source.to_string())?;
        let preset = profile_preset(&profile, &provider_preset(&provider));
        if preset.mode_available(&ModeChoice::Preset) {
            return Err("The retired profile mode must be unavailable".to_owned());
        }
        let options = preset.config(&ModeChoice::Advertised("actual-mode".to_owned()));
        let actual = serde_json::to_value(options).map_err(|source| source.to_string())?;
        let expected = json!({
            "provider": "custom-fixture",
            "model": "fixture-model",
            "modeId": "actual-mode",
            "thinkingOptionId": "medium",
            "providerOptions": { "fixture": ["opaque", false] },
            "systemPrompt": "Fixture instructions",
        });
        if actual == expected {
            Ok(())
        } else {
            Err(format!("Launch options: expected {expected}, got {actual}"))
        }
    }
}
