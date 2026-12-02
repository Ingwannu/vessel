//! Logical reading edges for controls and localized prose. GPUI's flex
//! direction and text alignment are explicit, so only the caller's
//! translated chrome adopts them. Editors and other literal values keep
//! their own layout and keyboard semantics.

use gpui::{Styled, TextAlign};

/// The direction of the surrounding localized interface.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum ReadingDirection {
    /// The first word or control is at the left edge.
    #[default]
    LeftToRight,
    /// The first word or control is at the right edge.
    RightToLeft,
}

impl ReadingDirection {
    /// Lay out a horizontal row in logical order without reordering children
    /// or changing their focus, accessibility or input registration.
    #[must_use]
    pub fn row<E: Styled>(self, element: E) -> E {
        match self {
            Self::LeftToRight => element.flex_row(),
            Self::RightToLeft => element.flex_row_reverse(),
        }
    }

    /// Align localized prose at its reading edge. GPUI's platform shaper
    /// still determines the order and shaping of the Unicode runs.
    #[must_use]
    pub fn align<E: Styled>(self, element: E) -> E {
        element.text_align(match self {
            Self::LeftToRight => TextAlign::Left,
            Self::RightToLeft => TextAlign::Right,
        })
    }
}
