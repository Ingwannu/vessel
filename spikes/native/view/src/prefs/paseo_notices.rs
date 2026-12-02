//! Local Paseo delivery defaults are independent of the Rust node's alert mode.
use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use super::{lenient, notifications::lenient_true};

const MAX_MUTED: usize = 128;

/// An opaque plugin ID from the daemon, bounded for local retention.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(try_from = "String", into = "String")]
pub struct NoticePlugin(String);

impl TryFrom<String> for NoticePlugin {
    type Error = &'static str;

    fn try_from(id: String) -> Result<Self, Self::Error> {
        if id.is_empty() || id.len() > 256 || id.trim() != id || id.chars().any(char::is_control) {
            return Err("invalid notice plugin ID");
        }
        Ok(Self(id))
    }
}

impl From<NoticePlugin> for String {
    fn from(value: NoticePlugin) -> Self {
        value.0
    }
}

impl NoticePlugin {
    /// Display and compare the original ID supplied by the daemon.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A setting changes independently so older or concurrent local edits survive.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PaseoNoticeSetting {
    /// Overall system delivery and election opt-out.
    System,
    /// Optional sound for delivered notifications.
    Sound,
    /// Agent requesting authorization.
    AgentPermission,
    /// Agent reporting an error.
    AgentError,
    /// Completed agent turn.
    AgentFinished,
    /// Terminal requires user input.
    TerminalInput,
    /// Terminal process finished.
    TerminalFinished,
    /// Whether any plugin notification can use system delivery.
    Plugins,
    /// Delivery for one exact plugin.
    Plugin(NoticePlugin),
}

// The desktop's typed values round-trip as JSON booleans so existing
// profiles and the scoped preference writer retain the same document shape.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(from = "bool", into = "bool")]
enum Delivery {
    #[default]
    Off,
    On,
}

impl From<bool> for Delivery {
    fn from(enabled: bool) -> Self {
        if enabled { Self::On } else { Self::Off }
    }
}

impl From<Delivery> for bool {
    fn from(delivery: Delivery) -> Self {
        matches!(delivery, Delivery::On)
    }
}

fn read_enabled<'de, D: serde::Deserializer<'de>>(decoder: D) -> Result<Delivery, D::Error> {
    lenient_true(decoder).map(Delivery::from)
}

/// Settings for GPUI's Paseo desktop, with the pinned Electron defaults.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default)]
pub struct PaseoNotices {
    #[serde(deserialize_with = "read_enabled")]
    system: Delivery,
    #[serde(deserialize_with = "read_enabled")]
    sound: Delivery,
    #[serde(deserialize_with = "read_enabled")]
    agent_permission: Delivery,
    #[serde(deserialize_with = "read_enabled")]
    agent_error: Delivery,
    #[serde(deserialize_with = "lenient")]
    agent_finished: Delivery,
    #[serde(deserialize_with = "read_enabled")]
    terminal_input: Delivery,
    #[serde(deserialize_with = "lenient")]
    terminal_finished: Delivery,
    #[serde(deserialize_with = "read_enabled")]
    plugins: Delivery,
    #[serde(deserialize_with = "lenient")]
    muted_plugins: BTreeSet<NoticePlugin>,
}

impl Default for PaseoNotices {
    fn default() -> Self {
        Self {
            system: Delivery::On,
            sound: Delivery::On,
            agent_permission: Delivery::On,
            agent_error: Delivery::On,
            agent_finished: Delivery::Off,
            terminal_input: Delivery::On,
            terminal_finished: Delivery::Off,
            plugins: Delivery::On,
            muted_plugins: BTreeSet::new(),
        }
    }
}

impl PaseoNotices {
    /// Omit legacy-equivalent defaults from documents that never changed them.
    #[must_use]
    pub fn is_default(&self) -> bool {
        self == &Self::default()
    }

    /// The stored choice, independent of the master switch.
    #[must_use]
    pub fn enabled(&self, setting: &PaseoNoticeSetting) -> bool {
        match setting {
            PaseoNoticeSetting::System => self.system,
            PaseoNoticeSetting::Sound => self.sound,
            PaseoNoticeSetting::AgentPermission => self.agent_permission,
            PaseoNoticeSetting::AgentError => self.agent_error,
            PaseoNoticeSetting::AgentFinished => self.agent_finished,
            PaseoNoticeSetting::TerminalInput => self.terminal_input,
            PaseoNoticeSetting::TerminalFinished => self.terminal_finished,
            PaseoNoticeSetting::Plugins => self.plugins,
            PaseoNoticeSetting::Plugin(plugin) => return !self.muted_plugins.contains(plugin),
        }
        .into()
    }

    pub(super) fn set(&mut self, setting: &PaseoNoticeSetting, on: bool) {
        let delivery = Delivery::from(on);
        match setting {
            PaseoNoticeSetting::System => self.system = delivery,
            PaseoNoticeSetting::Sound => self.sound = delivery,
            PaseoNoticeSetting::AgentPermission => self.agent_permission = delivery,
            PaseoNoticeSetting::AgentError => self.agent_error = delivery,
            PaseoNoticeSetting::AgentFinished => self.agent_finished = delivery,
            PaseoNoticeSetting::TerminalInput => self.terminal_input = delivery,
            PaseoNoticeSetting::TerminalFinished => self.terminal_finished = delivery,
            PaseoNoticeSetting::Plugins => self.plugins = delivery,
            PaseoNoticeSetting::Plugin(plugin) => {
                if on {
                    let _removed = self.muted_plugins.remove(plugin);
                } else if self.muted_plugins.len() < MAX_MUTED {
                    let _added = self.muted_plugins.insert(plugin.clone());
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_follow_pinned_paseo_without_enabling_finished_alerts() {
        let prefs = PaseoNotices::default();
        for setting in [
            PaseoNoticeSetting::System,
            PaseoNoticeSetting::Sound,
            PaseoNoticeSetting::AgentPermission,
            PaseoNoticeSetting::AgentError,
            PaseoNoticeSetting::TerminalInput,
            PaseoNoticeSetting::Plugins,
        ] {
            assert!(prefs.enabled(&setting));
        }
        assert!(!prefs.enabled(&PaseoNoticeSetting::AgentFinished));
        assert!(!prefs.enabled(&PaseoNoticeSetting::TerminalFinished));
    }

    #[test]
    fn master_and_plugin_preferences_are_independent() {
        let mut prefs = PaseoNotices::default();
        let plugin = PaseoNoticeSetting::Plugin(NoticePlugin("plugin/one".to_owned()));
        prefs.set(&plugin, false);
        prefs.set(&PaseoNoticeSetting::System, false);
        prefs.set(&PaseoNoticeSetting::System, true);
        assert!(!prefs.enabled(&plugin));
        assert!(prefs.enabled(&PaseoNoticeSetting::AgentPermission));
    }
}
