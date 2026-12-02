//! Own the combobox's search and highlight transitions so redraws retain the selected row.

use std::{cell::Cell, rc::Rc};

use gpui::{AnyElement, App, Bounds, Context, Pixels, Window};

use super::{ComboRow, ComboboxState, Leading, RowPlaces, anchor_probe};
use crate::field::TextField;

impl ComboboxState {
    /// A closed list; its search row redraws its owner as it is typed in.
    pub fn new<V: 'static>(window: &mut Window, cx: &mut Context<'_, V>) -> Self {
        Self::with_query_change(|_owner: &mut V, _text, cx| cx.notify(), window, cx)
    }

    /// A closed list whose owner also handles changes to its search query.
    /// Remote lists use this to search beyond the current page of results.
    pub fn with_query_change<V: 'static>(
        on_change: fn(&mut V, String, &mut Context<'_, V>),
        window: &mut Window,
        cx: &mut Context<'_, V>,
    ) -> Self {
        let search = TextField::with_change(
            "",
            |_owner: &mut V, _text, _window, _cx| {},
            on_change,
            window,
            cx,
        );
        Self {
            open: false,
            cycle: Rc::new(()),
            sheet: Rc::default(),
            return_to: crate::focus::ReturnFocus::default(),
            highlighted: None,
            highlighted_label: None,
            focus: cx.focus_handle(),
            search,
            header_leading: None,
            anchor: Rc::new(Cell::new(None)),
            tips: crate::Tooltips::new(),
            tip_places: RowPlaces::default(),
            submenus: None,
            submenu_depth: 0,
        }
    }

    /// Replace the provider header's leading artwork as its list changes.
    /// Kept in control state so existing header literals and callers retain
    /// their no-artwork behaviour; no node identity enters the kit.
    pub fn set_header_leading(&mut self, leading: Option<Leading>) {
        self.header_leading = leading;
    }

    /// Whether it is open.
    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.open
    }

    /// What is typed in its search row.
    #[must_use]
    pub fn query(&self, cx: &App) -> String {
        self.search.text(cx)
    }

    /// Put this in the trigger: it notes where the trigger is drawn, for
    /// the list to open from.
    #[must_use]
    pub fn anchor(&self) -> AnyElement {
        anchor_probe(&self.anchor)
    }

    /// Open next from where another trigger was drawn (one list shared by
    /// several triggers: a pill per feature, a row of the features sheet).
    pub fn set_anchor(&self, bounds: Option<Bounds<Pixels>>) {
        self.anchor.set(bounds);
    }

    /// Move to a selectable row while letting the highlight follow refreshed rows.
    pub(super) fn step(&mut self, rows: &[ComboRow], forward: bool) {
        let count = rows.len();
        if count == 0 {
            return;
        }
        let mut at = self.highlight_in(rows);
        for _ in 0..count {
            let next = match (at, forward) {
                (None, true) => 0,
                (None | Some(0), false) => count.saturating_sub(1),
                (Some(index), true) => index.saturating_add(1).checked_rem(count).unwrap_or(0),
                (Some(index), false) => index.saturating_sub(1),
            };
            at = Some(next);
            if let Some(row) = rows.get(next).filter(|row| !row.disabled) {
                self.highlighted = at;
                self.highlighted_label = Some(row.label.clone());
                return;
            }
        }
    }

    /// Recheck a highlighted row at activation because a new query can replace it.
    pub(super) fn choice(&self, rows: &[ComboRow]) -> Option<usize> {
        self.highlight_in(rows)
            .filter(|index| rows.get(*index).is_some_and(|row| !row.disabled))
    }

    /// The highlighted row among `rows`: at its index while the row there
    /// is the one highlighted, else the row of that label nearest to it
    /// (rows were added or removed above it); none when it is gone.
    pub(super) fn highlight_in(&self, rows: &[ComboRow]) -> Option<usize> {
        let index = self.highlighted?;
        let Some(label) = &self.highlighted_label else {
            return Some(index);
        };
        if rows.get(index).is_some_and(|row| &row.label == label) {
            return Some(index);
        }
        rows.iter()
            .enumerate()
            .filter(|(_, row)| &row.label == label)
            .min_by_key(|(at, _)| at.abs_diff(index))
            .map(|(at, _)| at)
    }
}
