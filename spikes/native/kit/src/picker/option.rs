//! The caller's logical option and its presentation. Keyboard traversal
//! remains with the combobox; direction only affects the row's display.

use gpui::SharedString;

use crate::reading_direction::ReadingDirection;

use super::{Leading, RowRole};

/// One row of a list.
#[derive(Debug, Clone, PartialEq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent facts a caller sets per row (opens, checked, disabled, separated)"
)]
pub struct ComboRow {
    /// Its words.
    pub label: SharedString,
    /// A line under them, muted (a mode's description, why an agent
    /// cannot start).
    pub detail: Option<SharedString>,
    /// What leads it.
    pub leading: Option<Leading>,
    /// Words at its right, muted ("3 models", "Loading").
    pub trailing: Option<SharedString>,
    /// It opens a list of its own (a chevron at its right).
    pub opens: bool,
    /// It is the one in effect (a check at its right).
    pub checked: bool,
    /// It cannot be chosen now.
    pub disabled: bool,
    /// A heading drawn above it (a group's name).
    pub heading: Option<SharedString>,
    /// A switch at its right, on or off (choosing the row flips it): an
    /// agent's on/off option at the top of the model list.
    pub switch: Option<bool>,
    /// A line under the label, muted, that may wrap (what an option is).
    pub note: Option<SharedString>,
    /// The whole label, when `label` is a shortened form of it (a branch
    /// cut in its middle): shown in a code-face tooltip on hover, as the
    /// kit's tooltip shows one (nothing on touch).
    pub tooltip: Option<SharedString>,
    /// The page it opens beside the list while the list has submenus
    /// ([`super::ComboboxState::set_submenus`]): a press, Enter or the pointer at
    /// rest opens it there and the screen's `chose` is not called.
    pub page: Option<crate::submenu::PageId>,
    /// A rule above it when a row is shown before it (Paseo's
    /// `MenuSeparator`: Create label after the labels, TRACKER 807).
    pub separated: bool,
    /// What it is to assistive technology (TRACKER 808).
    pub role: RowRole,
    /// Logical layout and alignment for localized controls.
    pub direction: ReadingDirection,
}

impl ComboRow {
    /// A plain row.
    #[must_use]
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            detail: None,
            leading: None,
            trailing: None,
            opens: false,
            checked: false,
            disabled: false,
            heading: None,
            switch: None,
            note: None,
            tooltip: None,
            page: None,
            separated: false,
            role: RowRole::Button,
            direction: ReadingDirection::LeftToRight,
        }
    }
}
