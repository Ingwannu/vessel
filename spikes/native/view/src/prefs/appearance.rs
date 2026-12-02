//! How the app looks: its theme, its two text sizes, the conversation's
//! width and display.

use std::fmt;

use serde::{Deserialize, Deserializer, Serialize};

use super::{ContentPixels, Maybe, Panel, lenient};

/// How the app looks.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Appearance {
    /// A named palette, or the system's light/dark choice.
    #[serde(deserialize_with = "lenient")]
    pub theme: Theme,
    /// The interface's text size.
    #[serde(deserialize_with = "lenient")]
    pub interface_size: InterfaceSize,
    /// Code's text size.
    #[serde(deserialize_with = "lenient")]
    pub code_size: CodeSize,
    /// How wide the conversation is.
    #[serde(deserialize_with = "lenient")]
    pub content_width: ContentWidth,
    /// How a conversation shows tool calls.
    #[serde(default = "legacy_display", deserialize_with = "stored_display")]
    pub conversation: ConversationDisplay,
    /// Open reasoning by default, including in the collapsed-tools display.
    #[serde(
        deserialize_with = "lenient",
        skip_serializing_if = "core::ops::Not::not"
    )]
    pub auto_expand_reasoning: bool,
    /// Whether wide conversations show the prompt navigation rail.
    #[serde(deserialize_with = "lenient")]
    pub chat_outline: Panel,
    /// Whether the app moves (Settings › Appearance › Animations).
    #[serde(deserialize_with = "lenient")]
    pub animations: Animations,
}

/// Whether the app's changes move (the owner's word 39: every change a
/// person causes has a short transition, and a setting turns them off so
/// every change is instant). Kept with the app's preferences only: the
/// page has no such setting yet (its motion follows the system's), and
/// the page's document ignores a field it does not know.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Animations {
    /// Transitions play (the default).
    #[default]
    On,
    /// Every change shows its end at once.
    Off,
}

impl Animations {
    /// Whether transitions play.
    #[must_use]
    pub const fn on(self) -> bool {
        matches!(self, Self::On)
    }
}

/// The app's colours.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    /// Whatever the system prefers, live.
    #[default]
    System,
    /// Light.
    Light,
    /// Dark.
    Dark,
    /// Paseo's neutral gray palette.
    Zinc,
    /// Paseo's blue-tinted palette.
    Midnight,
    /// Paseo's warm neutral palette.
    Claude,
    /// Paseo's slate-blue palette.
    Ghostty,
    /// Paseo's black-background palette.
    PureBlack,
}

impl Theme {
    /// Every theme, in the order Settings offers them.
    pub const ALL: [Self; 8] = [
        Self::System,
        Self::Light,
        Self::Dark,
        Self::Zinc,
        Self::Midnight,
        Self::Claude,
        Self::Ghostty,
        Self::PureBlack,
    ];

    /// The name shown in the theme picker, shared by Settings and setup.
    #[must_use]
    pub fn label(self, catalog: &'static crate::localization::Translator) -> &'static str {
        let words = catalog.theme_names();
        match self {
            Self::System => catalog.meta().system(),
            Self::Light => words.light(),
            Self::Dark => words.dark(),
            Self::Zinc => words.zinc(),
            Self::Midnight => words.midnight(),
            Self::Claude => words.claude(),
            Self::Ghostty => words.ghostty(),
            Self::PureBlack => words.pure_black(),
        }
    }

    /// Paseo's shortcut cycles the catalogue, independently of the
    /// System-first picker (`styles/theme.ts`, `getNextThemePreference`).
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Light => Self::Dark,
            Self::Dark => Self::System,
            Self::System => Self::Zinc,
            Self::Zinc => Self::Midnight,
            Self::Midnight => Self::Claude,
            Self::Claude => Self::Ghostty,
            Self::Ghostty => Self::PureBlack,
            Self::PureBlack => Self::Light,
        }
    }
}

#[cfg(test)]
mod theme_tests;

macro_rules! text_size {
    ($(#[$meta:meta])* $name:ident, $min:literal ..= $max:literal, $default:literal) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        #[serde(try_from = "u8", into = "u8")]
        pub struct $name(u8);

        impl $name {
            /// The smallest, in points.
            pub const MIN: u8 = $min;
            /// The largest, in points.
            pub const MAX: u8 = $max;

            /// The size, in points.
            #[must_use]
            pub const fn get(self) -> u8 {
                self.0
            }

            /// Every size, smallest first.
            #[must_use]
            pub fn all() -> Vec<Self> {
                (Self::MIN..=Self::MAX).map(Self).collect()
            }
        }

        impl Default for $name {
            fn default() -> Self {
                Self($default)
            }
        }

        impl TryFrom<u8> for $name {
            type Error = OutOfRange;

            fn try_from(points: u8) -> Result<Self, OutOfRange> {
                if (Self::MIN..=Self::MAX).contains(&points) {
                    Ok(Self(points))
                } else {
                    Err(OutOfRange { min: Self::MIN, max: Self::MAX })
                }
            }
        }

        impl From<$name> for u8 {
            fn from(size: $name) -> Self {
                size.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "{}", self.0)
            }
        }
    };
}

text_size! {
    /// The interface's text size, 12 to 20 points (14 unless chosen).
    InterfaceSize, 12 ..= 20, 14
}

text_size! {
    /// Code's text size, 10 to 18 points (12 unless chosen).
    CodeSize, 10 ..= 18, 12
}

/// A size outside its range.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OutOfRange {
    /// The smallest.
    pub min: u8,
    /// The largest.
    pub max: u8,
}

impl fmt::Display for OutOfRange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "a size is {} to {}", self.min, self.max)
    }
}

/// How wide the conversation is.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContentWidth {
    /// Follow the native conversation's current default.
    #[default]
    Comfortable,
    /// 1200 points (the wide preset).
    Wide,
    /// The window's width.
    Full,
    /// A validated native width in logical pixels.
    Pixels(ContentPixels),
}

impl ContentWidth {
    /// Every width, narrowest first.
    pub const ALL: [Self; 3] = [Self::Comfortable, Self::Wide, Self::Full];

    /// Choosing the already effective number preserves the original preference.
    #[must_use]
    pub fn commit(self, next: ContentPixels) -> Self {
        if self.points() == Some(next.get()) {
            self
        } else {
            Self::Pixels(next)
        }
    }

    /// Its width in points; `None` for the window's.
    #[must_use]
    pub const fn points(self) -> Option<u16> {
        match self {
            Self::Comfortable => Some(ContentPixels::DEFAULT.get()),
            Self::Wide => Some(1200),
            Self::Full => None,
            Self::Pixels(width) => Some(width.get()),
        }
    }
}

/// How a conversation shows tool calls.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConversationDisplay {
    /// Every tool call open.
    Full,
    /// Tool calls folded to a line.
    CollapseTools,
    /// Completed turns show a work summary and their final answer.
    #[default]
    CollapseTurns,
}

impl ConversationDisplay {
    /// In the order Settings offers them.
    pub const ALL: [Self; 3] = [Self::Full, Self::CollapseTools, Self::CollapseTurns];
}

const fn legacy_display() -> ConversationDisplay {
    ConversationDisplay::Full
}

fn stored_display<'de, D: Deserializer<'de>>(decoder: D) -> Result<ConversationDisplay, D::Error> {
    // A new profile begins with Collapse turns. An old or unrecognized
    // saved choice keeps its original Full fallback.
    Ok(Maybe::<ConversationDisplay>::deserialize(decoder)?
        .known()
        .unwrap_or_else(legacy_display))
}
