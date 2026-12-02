//! The Paseo desktop's keyboard owner. Routing reuses mounted pages and the
//! shared selection; the registry and preferences remain owned by view/link.

mod admission;
mod capture;
mod draw;
mod navigation;

use std::{borrow::Cow, collections::BTreeMap, time::Instant};

use gpui::{App, Context, InputPreference, KeystrokeEvent, ScrollHandle, Window, point, px};
use vessel_app_kit::theme::spacing::S0;
use vessel_app_kit::{TextField, command::CommandKey, focus::ReturnFocus, popup};
use vessel_app_view::{
    prefs::PreferenceChange,
    shortcuts::{
        Action, Held, KeyPress, Platform, chord_of,
        context::{CommandCenterState, FocusScope, ShortcutContext},
        default_context, effective_bindings,
        engine::{Consume, EffectiveBinding, Engine, KeyRepeat, Resolution, ShortcutIndex},
        migrated_overrides,
        sequence_capture::SequenceCapture,
    },
};

use self::admission::{action_admitted, key_admitted, mac_relative_tab, press_of};
use super::{Desktop, Route};
use crate::paseo::{
    settings::local_preferences::{self, LocalPreferences},
    terminal,
};

pub(super) use draw::{overlay, toolbar};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Overlay {
    Palette,
    Help,
    Edit,
}

pub(super) struct Keyboard {
    search: Option<TextField>,
    prior: ReturnFocus,
    overlay: Option<Overlay>,
    query: String,
    cursor: usize,
    scroll: ScrollHandle,
    capture: Option<SequenceCapture>,
    notice: Option<&'static str>,
    settings_return: Option<Route>,
    engine: Engine,
    bindings: Vec<EffectiveBinding<Action>>,
    held: Held,
    since: Instant,
}

impl Default for Keyboard {
    fn default() -> Self {
        Self {
            search: None,
            prior: ReturnFocus::default(),
            overlay: None,
            query: String::new(),
            cursor: 0,
            scroll: ScrollHandle::new(),
            capture: None,
            notice: None,
            settings_return: None,
            engine: Engine::default(),
            bindings: Vec::new(),
            held: Held::default(),
            since: Instant::now(),
        }
    }
}

impl Keyboard {
    pub(super) fn mount(&mut self, window: &mut Window, cx: &mut Context<'_, Desktop>) {
        if self.search.is_some() {
            return;
        }
        let search = TextField::with_change(
            "Search commands or workspaces",
            |_, _, _, _| {},
            Desktop::keyboard_searched,
            window,
            cx,
        );
        search.set_accessible_label("Command search", cx);
        self.search = Some(search);
        cx.set_global(terminal::DesktopTerminalKeyboard);
        self.refresh(cx);
        listen(window, cx);
    }

    fn refresh(&mut self, cx: &App) {
        let defaults = BTreeMap::new();
        let saved = local_preferences::preferences(cx).map_or(&defaults, |prefs| &prefs.shortcuts);
        let bindings = effective_bindings(saved, platform_context()).unwrap_or_default();
        let context = platform_context();
        let overrides = migrated_overrides(saved, context);
        let mut admitted: Vec<_> = bindings
            .into_iter()
            .filter(|binding| supported(binding.action))
            .collect();
        if context.platform == Platform::Mac {
            for binding in &mut admitted {
                if !overrides.contains_key(&binding.id)
                    && let Some(default) = mac_relative_tab(binding.action)
                {
                    binding.keys = default;
                }
            }
        }
        if self.bindings != admitted {
            self.bindings = admitted;
            self.reset_keys();
        }
    }

    pub(super) fn reset_keys(&mut self) {
        self.engine.reset();
        self.held.release();
    }

    pub(super) fn route_changed(&mut self, previous: Route, next: Route) {
        self.engine.reset();
        if next == Route::Settings && previous != Route::Settings {
            self.settings_return = Some(previous);
        }
    }

    pub(super) fn release(&mut self) {
        self.held.release();
    }

    pub(super) const fn is_open(&self) -> bool {
        self.overlay.is_some()
    }
}

fn listen(window: &mut Window, cx: &mut Context<'_, Desktop>) {
    let this = cx.weak_entity();
    cx.intercept_keystrokes(move |event, window, cx| {
        drop(this.update(cx, |desktop, cx| desktop.keyboard_press(event, window, cx)));
    })
    .detach();
    cx.observe_window_activation(window, |desktop, window, cx| {
        if !window.is_window_active() {
            desktop.keyboard.reset_keys();
            desktop.keyboard.capture = None;
            cx.notify();
        }
    })
    .detach();
    cx.observe_global::<LocalPreferences>(|desktop, cx| {
        desktop.keyboard.refresh(cx);
        cx.notify();
    })
    .detach();
}

fn platform_context() -> ShortcutContext {
    default_context(Platform::native())
}

fn supported(action: Action) -> bool {
    matches!(
        action,
        Action::Palette
            | Action::Help
            | Action::Settings
            | Action::CycleTheme
            | Action::JumpSession
            | Action::PreviousSession
            | Action::NextSession
            | Action::JumpTab
            | Action::PreviousTab
            | Action::NextTab
    )
}

impl Desktop {
    fn keyboard_press(
        &mut self,
        event: &KeystrokeEvent,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        if !window.is_visible()
            || event.keystroke.modifiers.function
            || matches!(event.input_preference, InputPreference::CharacterInput)
            || TextField::focused_composing(window, cx)
        {
            self.keyboard.reset_keys();
            return;
        }
        let press = press_of(event, window);
        if self.keyboard.capture.is_some() {
            if self.record_shortcut(&press, cx) {
                cx.stop_propagation();
            }
            return;
        }
        let mut context = platform_context();
        if let Some(overlay) = self.keyboard.overlay {
            if overlay != Overlay::Palette {
                return;
            }
            context.command_center = CommandCenterState::Open;
            context.focus = FocusScope::CommandCenter;
        } else if event
            .context_stack
            .iter()
            .any(|entry| entry.contains(popup::KEY_CONTEXT))
        {
            self.keyboard.reset_keys();
            return;
        } else if self.route == Route::Terminal
            && self
                .page()
                .is_some_and(|view| terminal::terminal_tab_focused(&view, window, cx))
        {
            context.focus = FocusScope::Terminal;
        } else if event
            .context_stack
            .iter()
            .any(|entry| entry.contains("Input"))
        {
            context.focus = FocusScope::Editable;
        }
        if !key_admitted(&press, context) {
            self.keyboard.reset_keys();
            return;
        }
        self.resolve_keyboard(&press, context, window, cx);
    }

    fn resolve_keyboard(
        &mut self,
        press: &KeyPress,
        context: ShortcutContext,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let keyboard = &mut self.keyboard;
        let repeat =
            if chord_of(press, context.platform).is_some_and(|chord| keyboard.held.press(&chord)) {
                KeyRepeat::Repeated
            } else {
                KeyRepeat::Initial
            };
        let bindings = if matches!(
            context.focus,
            FocusScope::Editable | FocusScope::CommandCenter | FocusScope::Terminal
        ) {
            Cow::Owned(
                keyboard
                    .bindings
                    .iter()
                    .filter(|binding| {
                        action_admitted(binding.action, context)
                            && binding.keys.chords().nth(1).is_none()
                    })
                    .cloned()
                    .collect(),
            )
        } else {
            Cow::Borrowed(keyboard.bindings.as_slice())
        };
        let found = keyboard.engine.resolve_keypress(
            press,
            repeat,
            keyboard.since.elapsed(),
            context,
            &bindings,
        );
        match found {
            Resolution::Waiting => cx.stop_propagation(),
            Resolution::Run {
                action,
                index,
                stop_propagation,
                ..
            } if action_admitted(action, context)
                && self.run_keyboard(action, index, repeat, window, cx)
                && stop_propagation == Consume::Yes =>
            {
                cx.stop_propagation();
            }
            Resolution::Pass | Resolution::Run { .. } => {}
        }
    }

    fn run_keyboard(
        &mut self,
        action: Action,
        index: Option<ShortcutIndex>,
        repeat: KeyRepeat,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) -> bool {
        match action {
            Action::Palette if repeat == KeyRepeat::Initial => {
                self.toggle_overlay(Overlay::Palette, window, cx);
            }
            Action::Help if repeat == KeyRepeat::Initial => {
                self.toggle_overlay(Overlay::Help, window, cx);
            }
            Action::Settings if repeat == KeyRepeat::Initial => {
                let destination = if self.route == Route::Settings {
                    self.keyboard.settings_return.unwrap_or(Route::Projects)
                } else {
                    Route::Settings
                };
                self.show(destination, cx);
            }
            Action::CycleTheme if repeat == KeyRepeat::Initial => {
                let Some(prefs) = local_preferences::preferences(cx) else {
                    return false;
                };
                let next = prefs.appearance.theme.next();
                local_preferences::request_change(PreferenceChange::Theme(next), &self.runtime, cx);
            }
            Action::JumpSession | Action::PreviousSession | Action::NextSession => {
                return self.move_workspace(action, index, cx);
            }
            Action::JumpTab | Action::PreviousTab | Action::NextTab => {
                return self.move_tab(action, index, cx);
            }
            Action::Palette
            | Action::Help
            | Action::Settings
            | Action::CycleTheme
            | Action::SearchFiles
            | Action::NewWindow
            | Action::CloseWindow
            | Action::Fullscreen
            | Action::ZoomIn
            | Action::ZoomOut
            | Action::ActualSize
            | Action::OpenProject
            | Action::NewSession
            | Action::PinWorkspace
            | Action::ArchiveWorkspace
            | Action::GoBoard
            | Action::GoMachines
            | Action::GoSync
            | Action::GoDevices
            | Action::NewTab
            | Action::TabAgent
            | Action::NewTerminal
            | Action::TabBrowser
            | Action::TabChanges
            | Action::TabFiles
            | Action::CloseTab
            | Action::SplitRight
            | Action::SplitDown
            | Action::FocusLeft
            | Action::FocusRight
            | Action::FocusUp
            | Action::FocusDown
            | Action::MoveTabLeft
            | Action::MoveTabRight
            | Action::MoveTabUp
            | Action::MoveTabDown
            | Action::ClosePane
            | Action::ToggleSidebar
            | Action::ToggleInspector
            | Action::ToggleSidebars
            | Action::ToggleFocus
            | Action::FocusComposer
            | Action::CycleMode
            | Action::ToggleVoice
            | Action::ToggleDictation
            | Action::Interrupt
            | Action::MuteVoice
            | Action::ConfirmDictation
            | Action::Find
            | Action::SteerQueued
            | Action::EditQueued => return false,
        }
        true
    }

    fn toggle_overlay(&mut self, kind: Overlay, window: &mut Window, cx: &mut Context<'_, Self>) {
        if self.keyboard.overlay == Some(kind) {
            self.close_keyboard(window, cx);
        } else {
            self.open_keyboard(kind, window, cx);
        }
    }

    fn open_keyboard(&mut self, kind: Overlay, window: &mut Window, cx: &mut Context<'_, Self>) {
        let keyboard = &mut self.keyboard;
        let Some(search) = &keyboard.search else {
            return;
        };
        keyboard.prior.remember(window, cx);
        keyboard.overlay = Some(kind);
        keyboard.engine.reset();
        keyboard.capture = None;
        keyboard.notice = None;
        keyboard.query.clear();
        keyboard.cursor = 0;
        keyboard.scroll.set_offset(point(px(S0), px(S0)));
        search.clear(window, cx);
        search.set_placeholder(
            if kind == Overlay::Palette {
                "Search commands or workspaces"
            } else {
                "Search keyboard shortcuts"
            },
            window,
            cx,
        );
        search.focus(window, cx);
        cx.notify();
    }

    fn close_keyboard(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        let keyboard = &mut self.keyboard;
        keyboard.overlay = None;
        keyboard.capture = None;
        keyboard.engine.reset();
        if let Some(search) = &keyboard.search {
            keyboard
                .prior
                .restore_if_owned(&search.focus_handle(cx), window, cx);
        }
        cx.notify();
    }

    fn keyboard_searched(&mut self, query: String, cx: &mut Context<'_, Self>) {
        self.keyboard.query = query;
        self.keyboard.cursor = 0;
        self.keyboard.scroll.set_offset(point(px(S0), px(S0)));
        cx.notify();
    }

    fn keyboard_overlay_key(
        &mut self,
        key: CommandKey,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        if key == CommandKey::Escape {
            self.close_keyboard(window, cx);
            return;
        }
        if self.keyboard.overlay != Some(Overlay::Palette) {
            return;
        }
        let rows = self.palette_rows(cx);
        if rows.is_empty() {
            return;
        }
        let last = rows.len().saturating_sub(1);
        let cursor = self.keyboard.cursor.min(last);
        match key {
            CommandKey::Up => {
                self.keyboard.cursor = if cursor == 0 {
                    last
                } else {
                    cursor.saturating_sub(1)
                };
            }
            CommandKey::Down => {
                self.keyboard.cursor = if cursor == last {
                    0
                } else {
                    cursor.saturating_add(1)
                };
            }
            CommandKey::Enter => {
                if let Some(row) = rows.get(cursor) {
                    self.choose_command(&row.target, window, cx);
                }
                return;
            }
            CommandKey::Escape => return,
        }
        self.keyboard.scroll.scroll_to_item(self.keyboard.cursor);
        cx.notify();
    }
}
