//! Translate GPUI keys and protect editable and terminal focus before the
//! shared engine can consume a prefix.

use gpui::{KeystrokeEvent, Window};
use vessel_app_view::shortcuts::{
    Action, KeyPress, Platform, code_of,
    context::{FocusScope, ShortcutContext},
    engine::ShortcutIndex,
    sequence::KeySequence,
};

pub(super) fn press_of(event: &KeystrokeEvent, window: &Window) -> KeyPress {
    let stroke = &event.keystroke;
    let code = code_of(&stroke.key);
    // GPUI can fold Shift into braces or a question mark, dropping the bit
    // used by the default tab and Help shortcuts. The window retains it.
    let shift = stroke.modifiers.shift
        || matches!(code.as_str(), "BracketLeft" | "BracketRight" | "Slash")
            && window.modifiers().shift;
    KeyPress {
        key: stroke
            .key_char
            .clone()
            .unwrap_or_else(|| stroke.key.clone()),
        code,
        ctrl: stroke.modifiers.control,
        alt: stroke.modifiers.alt,
        shift,
        meta: stroke.modifiers.platform,
    }
}

pub(super) fn mac_relative_tab(action: Action) -> Option<KeySequence> {
    // Vessel 1's Mac desktop reserves Cmd+Shift+[ and ]; the shared legacy
    // native registry still carries the browser/non-Mac Alt+Shift default.
    let combo = match action {
        Action::PreviousTab => "Cmd+Shift+[",
        Action::NextTab => "Cmd+Shift+]",
        Action::Palette
        | Action::SearchFiles
        | Action::Help
        | Action::Settings
        | Action::CycleTheme
        | Action::NewWindow
        | Action::CloseWindow
        | Action::Fullscreen
        | Action::ZoomIn
        | Action::ZoomOut
        | Action::ActualSize
        | Action::OpenProject
        | Action::NewSession
        | Action::JumpSession
        | Action::PreviousSession
        | Action::NextSession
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
        | Action::JumpTab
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
        | Action::EditQueued => return None,
    };
    KeySequence::parse(combo).ok()
}

fn terminal_tab_key(press: &KeyPress, platform: Platform) -> bool {
    let relative = matches!(press.code.as_str(), "BracketLeft" | "BracketRight");
    let digit = ShortcutIndex::from_key(&press.key).is_some()
        || press
            .code
            .strip_prefix("Digit")
            .and_then(ShortcutIndex::from_key)
            .is_some();
    match platform {
        Platform::Mac if relative => press.meta && press.shift && !press.alt && !press.ctrl,
        Platform::Other if relative => press.alt && press.shift && !press.meta && !press.ctrl,
        Platform::Mac => digit && press.meta && press.alt && !press.shift && !press.ctrl,
        Platform::Other => digit && press.alt && !press.meta && !press.shift && !press.ctrl,
    }
}

pub(super) fn key_admitted(press: &KeyPress, context: ShortcutContext) -> bool {
    if context.focus == FocusScope::Terminal {
        return terminal_tab_key(press, context.platform);
    }
    if !matches!(
        context.focus,
        FocusScope::Editable | FocusScope::CommandCenter
    ) {
        return true;
    }
    // A custom chord may never claim text/caret editing keys. A single
    // explicit platform accelerator is allowed to open/close app chrome.
    let primary = match context.platform {
        Platform::Mac => press.meta && !press.ctrl,
        Platform::Other => press.ctrl && !press.meta,
    };
    primary
        && !press.alt
        && !press.shift
        && (press.key.eq_ignore_ascii_case("k") || press.key == ",")
}

pub(super) fn action_admitted(action: Action, context: ShortcutContext) -> bool {
    match context.focus {
        FocusScope::Editable => matches!(action, Action::Palette | Action::Settings),
        FocusScope::CommandCenter => action == Action::Palette,
        FocusScope::Terminal => matches!(
            action,
            Action::PreviousTab | Action::NextTab | Action::JumpTab
        ),
        FocusScope::MessageInput | FocusScope::Browser | FocusScope::Other => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vessel_app_view::shortcuts::default_context;

    #[test]
    fn editor_admits_only_the_explicit_global_accelerators() {
        let mut context = default_context(Platform::Other);
        context.focus = FocusScope::Editable;
        let mut press = KeyPress {
            key: "k".to_owned(),
            code: "KeyK".to_owned(),
            ctrl: false,
            alt: false,
            shift: false,
            meta: false,
        };
        assert!(!key_admitted(&press, context));
        press.ctrl = true;
        assert!(key_admitted(&press, context));
        assert!(action_admitted(Action::Palette, context));
        assert!(!action_admitted(Action::Help, context));
        press.alt = true;
        assert!(!key_admitted(&press, context));
        press.alt = false;
        "v".clone_into(&mut press.key);
        assert!(!key_admitted(&press, context));
    }
}
