//! Validated numeric content width. Default following is a choice, not a
//! serialized copy of today's default pixel count.
use serde::{Deserialize, Serialize};

/// A concrete content maximum width, in logical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "u16", into = "u16")]
pub struct ContentPixels(u16);

impl ContentPixels {
    /// Smallest explicit content width.
    pub const MIN: u16 = 600;
    /// Largest explicit content width.
    pub const MAX: u16 = 4000;
    /// Current default, resolved afresh by a following preference.
    pub const DEFAULT: Self = Self(820);

    /// The validated width in pixels.
    #[must_use]
    pub const fn get(self) -> u16 {
        self.0
    }
}

/// An explicit width outside the source range.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error(
    "content width must be {} to {} pixels",
    ContentPixels::MIN,
    ContentPixels::MAX
)]
pub struct WidthError;

impl TryFrom<u16> for ContentPixels {
    type Error = WidthError;
    fn try_from(value: u16) -> Result<Self, Self::Error> {
        if (Self::MIN..=Self::MAX).contains(&value) {
            Ok(Self(value))
        } else {
            Err(WidthError)
        }
    }
}
impl From<ContentPixels> for u16 {
    fn from(width: ContentPixels) -> Self {
        width.0
    }
}

impl ContentPixels {
    /// Normalize a finite numeric draft at commit time. Invalid input keeps
    /// the current width. Flooring and clamping match the reference's field.
    #[must_use]
    pub fn from_draft(text: &str) -> Option<Self> {
        let value = text.trim().parse::<f64>().ok()?;
        if !value.is_finite() {
            return None;
        }
        let bounded = value
            .floor()
            .clamp(f64::from(Self::MIN), f64::from(Self::MAX));
        // The same canonical integer text is used by the field. This keeps
        // the float-to-integer boundary checked without a lossy cast.
        bounded
            .to_string()
            .parse::<u16>()
            .ok()
            .and_then(|width| Self::try_from(width).ok())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prefs::{Appearance, ContentWidth, Theme};

    #[test]
    fn numeric_content_width_is_bounded_and_preserves_legacy_pref_values() {
        for (draft, expected) in [
            ("1590.75", Some(1590)),
            ("-5", Some(600)),
            ("1e6", Some(4000)),
            ("NaN", None),
            ("", None),
            ("about 900", None),
        ] {
            assert_eq!(
                ContentPixels::from_draft(draft).map(ContentPixels::get),
                expected
            );
        }
        let default = ContentWidth::default();
        assert_eq!(default.commit(ContentPixels::DEFAULT), default);
        for (raw, expected) in [
            (r#""comfortable""#, Some(820)),
            (r#""wide""#, Some(1200)),
            (r#"{"pixels":1152}"#, Some(1152)),
            (r#""full""#, None),
            (r#"{"pixels":1330}"#, Some(1330)),
            (r#"{"pixels":599}"#, Some(820)),
        ] {
            let choice = format!(r#"{{"content_width":{raw},"theme":"dark"}}"#);
            let read: Appearance = serde_json::from_str(&choice).unwrap();
            assert_eq!(read.theme, Theme::Dark);
            assert_eq!(read.content_width.points(), expected);
            let saved = serde_json::to_string(&read).unwrap();
            assert_eq!(serde_json::from_str::<Appearance>(&saved).unwrap(), read);
        }
    }
}
