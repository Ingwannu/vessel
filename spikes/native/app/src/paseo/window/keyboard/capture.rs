//! Edit the same stable binding IDs used by runtime resolution. Recording
//! changes no preference until Done, and conflicts leave both bindings intact.

use gpui::{App, Context, Window};
use vessel_app_view::{
    prefs::{ActionId, PreferenceChange, ShortcutEdits},
    shortcuts::{
        Action, KeyPress, chord_caps,
        definitions::Definition,
        engine::Payload,
        input::{InputConversion, ShortcutInput},
        rebinding::{self, Edit},
        sequence_capture::{CaptureRole, CaptureVerdict, SequenceCapture},
        visible_definitions,
    },
};

use super::{Desktop, Overlay, local_preferences, platform_context, supported};

pub(super) fn rows() -> Vec<&'static Definition<Action>> {
    visible_definitions(platform_context())
        .unwrap_or_default()
        .into_iter()
        .filter(|definition| supported(definition.action))
        .collect()
}

pub(super) fn label(action: Action, cx: &App) -> &str {
    local_preferences::words(cx).map_or_else(
        || match action {
            Action::Palette => "Toggle command center",
            Action::Help => "Show keyboard shortcuts",
            Action::Settings => "Toggle settings",
            Action::CycleTheme => "Cycle theme",
            Action::JumpSession => "Jump to workspace",
            Action::PreviousSession => "Previous workspace",
            Action::NextSession => "Next workspace",
            Action::SearchFiles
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
            | Action::JumpTab
            | Action::PreviousTab
            | Action::NextTab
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
            | Action::EditQueued => "Keyboard shortcut",
        },
        |words| vessel_app_view::shortcuts::action_label(action, words),
    )
}

pub(super) fn chord_label(chord: &vessel_app_view::shortcuts::Chord) -> String {
    let platform = platform_context().platform;
    let caps = chord_caps(chord, platform);
    let join = if platform == vessel_app_view::shortcuts::Platform::Mac {
        ""
    } else {
        "+"
    };
    caps.join(join)
}

impl Desktop {
    pub(super) fn begin_capture(
        &mut self,
        id: &ActionId,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        if self.keyboard.overlay != Some(Overlay::Edit) {
            return;
        }
        let Some(definition) = rows().into_iter().find(|definition| &definition.id == id) else {
            return;
        };
        let role = if definition.payload == Payload::Index {
            CaptureRole::Index
        } else {
            CaptureRole::Ordinary
        };
        self.keyboard.reset_keys();
        self.keyboard.notice = None;
        self.keyboard.capture = Some(SequenceCapture::new(id.clone(), role));
        if let Some(search) = &self.keyboard.search {
            search.focus(window, cx);
        }
        cx.notify();
    }

    pub(super) fn record_shortcut(&mut self, press: &KeyPress, cx: &mut Context<'_, Self>) -> bool {
        let mut context = platform_context();
        context.admission = vessel_app_view::shortcuts::context::Admission::Capturing;
        let InputConversion::Input(input) = ShortcutInput::from_press(press, context.platform)
        else {
            return false;
        };
        let Some(chord) = input.recording_chord() else {
            return false;
        };
        if self.keyboard.held.press(&chord) {
            return true;
        }
        let Some(capture) = &mut self.keyboard.capture else {
            return false;
        };
        if chord.key == "Backspace"
            && !(chord.primary || chord.ctrl || chord.alt || chord.shift || chord.meta)
        {
            capture.back();
        } else {
            capture.press(chord, context);
        }
        cx.notify();
        true
    }

    pub(super) fn capture_verdict(&self, capture: &SequenceCapture) -> CaptureVerdict {
        rows()
            .into_iter()
            .find(|definition| definition.id == capture.binding)
            .map_or(CaptureVerdict::Waiting, |definition| {
                capture.verdict(definition.when, platform_context(), &self.keyboard.bindings)
            })
    }

    pub(super) fn accept_capture(&mut self, cx: &mut Context<'_, Self>) {
        let Some(capture) = self.keyboard.capture.as_ref() else {
            return;
        };
        if let CaptureVerdict::Ready { keys, conflicts } = self.capture_verdict(capture)
            && conflicts.is_empty()
        {
            let id = capture.binding.clone();
            self.edit_shortcut(&id, Edit::Replace(&keys), cx);
        }
    }

    pub(super) fn edit_shortcut(
        &mut self,
        id: &ActionId,
        edit: Edit<'_>,
        cx: &mut Context<'_, Self>,
    ) {
        let Some(prefs) = local_preferences::preferences(cx) else {
            self.keyboard.notice = Some("App preferences are unavailable.");
            cx.notify();
            return;
        };
        let edits = rebinding::edit(&prefs.shortcuts, platform_context(), id, edit)
            .ok()
            .and_then(|edits| ShortcutEdits::try_from(edits).ok());
        let Some(edits) = edits else {
            self.keyboard.notice = Some("This shortcut could not be changed.");
            cx.notify();
            return;
        };
        self.keyboard.capture = None;
        self.keyboard.notice = None;
        self.keyboard.reset_keys();
        local_preferences::request_change(PreferenceChange::Shortcuts { edits }, &self.runtime, cx);
        cx.notify();
    }

    pub(super) fn cancel_capture(&mut self, cx: &mut Context<'_, Self>) {
        self.keyboard.capture = None;
        self.keyboard.reset_keys();
        cx.notify();
    }
}
