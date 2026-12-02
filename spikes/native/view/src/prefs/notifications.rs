//! Announcement settings for the native Rust-node experience.

use serde::{Deserialize, Deserializer, Serialize};

use super::lenient;

/// How sessions are announced.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Notifications {
    /// How a session that needs the person, or finished, is announced.
    #[serde(deserialize_with = "lenient")]
    pub alerts: Alerts,
    /// A count of notices in the window's title.
    #[serde(deserialize_with = "lenient_true")]
    pub title: bool,
}

impl Default for Notifications {
    fn default() -> Self {
        Self {
            alerts: Alerts::default(),
            title: true,
        }
    }
}

/// Preserve fields that default to on when a stored value is unreadable.
pub(super) fn lenient_true<'de, D: Deserializer<'de>>(deserializer: D) -> Result<bool, D::Error> {
    let read: Option<bool> = lenient(deserializer)?;
    Ok(read.unwrap_or(true))
}

/// How a notice is announced.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Alerts {
    /// Not at all.
    #[default]
    Off,
    /// A system notification.
    System,
    /// A sound.
    Sound,
    /// Both.
    SystemAndSound,
}

impl Alerts {
    /// Every way, in the order Settings offers them (the page's select).
    pub const ALL: [Self; 4] = [Self::Off, Self::System, Self::Sound, Self::SystemAndSound];

    /// Whether the system's notification is shown.
    #[must_use]
    pub const fn system(self) -> bool {
        matches!(self, Self::System | Self::SystemAndSound)
    }

    /// Whether the sound plays.
    #[must_use]
    pub const fn sound(self) -> bool {
        matches!(self, Self::Sound | Self::SystemAndSound)
    }
}
