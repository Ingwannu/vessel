//! Route the native terminal's keys, clipboard, and composition input to the
//! current attachment. The runtime validates the terminal again before sending.

use std::ops::Range;

use gpui::{EntityInputHandler, KeyDownEvent, Point, UTF16Selection};
use vessel_app_kit::terminal_grid::cell_size;
use vessel_app_kit::ui::{Bounds, Context, Pixels, Window};
use vessel_app_view::terminal::grid::Bracketed;
use vessel_app_view::terminal::{Key, MAX_PASTE_PENDING, encode_key, encode_paste};

use crate::areas::terminal::font_size;
use crate::areas::terminal_tabs::input::{character, is_paste, mods_of, named};

use super::Page;
use super::worker::Stage;

impl Page {
    pub(super) fn key(&mut self, event: &KeyDownEvent, cx: &mut Context<'_, Self>) {
        if self.state.stage != Stage::Live {
            return;
        }
        let stroke = &event.keystroke;
        if is_paste(stroke)
            && let Some(text) = cx.read_from_clipboard().and_then(|item| item.text())
        {
            let mode = self
                .state
                .screen
                .as_ref()
                .map_or(Bracketed::Off, |screen| screen.bracketed);
            self.send_text(encode_paste(&text, mode), cx);
            cx.stop_propagation();
            return;
        }
        let modifiers = stroke.modifiers;
        if modifiers.platform || (modifiers.control && modifiers.alt && stroke.key_char.is_some()) {
            return;
        }
        let key = named(&stroke.key).map(Key::Named).or_else(|| {
            (modifiers.control || modifiers.alt)
                .then(|| character(&stroke.key))
                .flatten()
                .map(Key::Char)
        });
        if let Some(key) = key {
            let cursor = self
                .state
                .screen
                .as_ref()
                .map(|screen| screen.cursor_keys)
                .unwrap_or_default();
            self.send_text(encode_key(key, mods_of(modifiers), cursor), cx);
            cx.stop_propagation();
        }
    }

    fn send_text(&mut self, text: String, cx: &mut Context<'_, Self>) {
        if text.is_empty()
            || self.state.stage != Stage::Live
            || self.state.workspace != self.workspace
        {
            return;
        }
        if text.len() > MAX_PASTE_PENDING {
            self.local_error = Some("This paste is too large");
            cx.notify();
            return;
        }
        if let Some(terminal) = self.state.selected.clone() {
            if let Some(action) = self.controls.input(terminal, text) {
                let _accepted = self.action(action, cx);
            } else {
                self.local_error = Some("Terminal input is backed up");
                cx.notify();
            }
        }
    }
}

impl EntityInputHandler for Page {
    fn text_for_range(
        &mut self,
        _range: Range<usize>,
        _adjusted_range: &mut Option<Range<usize>>,
        _window: &mut Window,
        _cx: &mut Context<'_, Self>,
    ) -> Option<String> {
        None
    }

    fn selected_text_range(
        &mut self,
        _ignore_disabled_input: bool,
        _window: &mut Window,
        _cx: &mut Context<'_, Self>,
    ) -> Option<UTF16Selection> {
        let end = self
            .preedit
            .as_deref()
            .map_or(0, |text| text.encode_utf16().count());
        Some(UTF16Selection {
            range: end..end,
            reversed: false,
        })
    }

    fn marked_text_range(
        &self,
        _window: &mut Window,
        _cx: &mut Context<'_, Self>,
    ) -> Option<Range<usize>> {
        self.preedit
            .as_deref()
            .map(|text| 0..text.encode_utf16().count())
    }

    fn unmark_text(&mut self, _window: &mut Window, cx: &mut Context<'_, Self>) {
        self.preedit = None;
        cx.notify();
    }

    fn replace_text_in_range(
        &mut self,
        _range: Option<Range<usize>>,
        text: &str,
        _window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        self.preedit = None;
        self.send_text(text.to_owned(), cx);
        cx.notify();
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        _range: Option<Range<usize>>,
        text: &str,
        _new_selected_range: Option<Range<usize>>,
        _window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        self.preedit = (!text.is_empty()).then(|| text.to_owned());
        cx.notify();
    }

    fn bounds_for_range(
        &mut self,
        _range: Range<usize>,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        _cx: &mut Context<'_, Self>,
    ) -> Option<Bounds<Pixels>> {
        Some(
            self.cursor_bounds(bounds, cell_size(window, font_size()))
                .unwrap_or(bounds),
        )
    }

    fn character_index_for_point(
        &mut self,
        _point: Point<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<'_, Self>,
    ) -> Option<usize> {
        None
    }
}
