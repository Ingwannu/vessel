//! App-local settings changes settle only after the link's atomic write.
//! While they are pending, saves of recent launches and layout metadata
//! cannot put a snapshot of the old settings back into the file.

mod draw;
pub(super) use draw::{actions, restore_dialog};

use vessel_app_kit::DialogState;
use vessel_app_kit::ui::{Context, Window};
use vessel_app_link::Command;
use vessel_app_link::preference_store::{Action, Answer, Ask, Problem};
use vessel_app_view::devices::{Ticket, Tickets};
use vessel_app_view::prefs::{Kept, Preferences};
use vessel_app_view::settings::Section;

use super::{apply_composer, apply_presentation};
use crate::routes::Route;
use crate::shell::Shell;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Phase {
    #[default]
    Idle,
    Choosing(Ticket),
    Confirming,
    Saving(Ticket),
}

pub(super) struct State {
    phase: Phase,
    tickets: Tickets,
    dialog: DialogState,
    answer: Option<Result<Box<Preferences>, Problem>>,
    status: Option<Result<(), Problem>>,
}

impl State {
    pub(super) fn new(cx: &mut Context<'_, Shell>) -> Self {
        Self {
            phase: Phase::Idle,
            tickets: Tickets::default(),
            dialog: DialogState::new(cx),
            answer: None,
            status: None,
        }
    }

    pub(super) fn abandon_chooser(&mut self) {
        if matches!(self.phase, Phase::Choosing(_)) {
            self.phase = Phase::Idle;
        }
    }
}

impl Shell {
    pub(crate) fn saving_app_settings(&self) -> bool {
        matches!(self.areas.settings.store.phase, Phase::Saving(_))
    }

    fn general_settings_visible(&self) -> bool {
        self.route == Route::Settings && self.areas.settings.section == Section::General
    }

    fn available_app_settings(&self) -> bool {
        matches!(&self.prefs.kept, Kept::File { .. })
    }

    fn choose_settings_import(&mut self, cx: &mut Context<'_, Self>) {
        if !self.general_settings_visible()
            || !self.available_app_settings()
            || self.areas.settings.store.phase != Phase::Idle
        {
            return;
        }
        let state = &mut self.areas.settings.store;
        let Ok(ticket) = state.tickets.next_ticket() else {
            state.status = Some(Err(Problem::Unavailable));
            cx.notify();
            return;
        };
        state.phase = Phase::Choosing(ticket);
        state.status = None;
        let picked = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(self.words.general().import_previous_settings().into()),
        });
        cx.spawn(async move |this, cx| {
            let selected = match picked.await {
                Ok(Ok(paths)) => Ok(paths.and_then(|paths| paths.into_iter().next())),
                Ok(Err(_)) | Err(_) => Err(Problem::ReadImport),
            };
            let _closed = this.update(cx, |shell, cx| {
                shell.settings_import_picked(ticket, selected, cx);
            });
        })
        .detach();
        cx.notify();
    }

    fn settings_import_picked(
        &mut self,
        ticket: Ticket,
        picked: Result<Option<std::path::PathBuf>, Problem>,
        cx: &mut Context<'_, Self>,
    ) {
        let visible = self.general_settings_visible();
        let state = &mut self.areas.settings.store;
        if state.phase != Phase::Choosing(ticket) {
            return;
        }
        state.phase = Phase::Idle;
        if visible {
            match picked {
                Ok(Some(path)) => self.write_app_settings(Action::Import(path), cx),
                Ok(None) => {}
                Err(error) => state.status = Some(Err(error)),
            }
        }
        cx.notify();
    }

    fn ask_restore_defaults(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        if self.general_settings_visible() && self.areas.settings.store.phase == Phase::Idle {
            let available = self.available_app_settings();
            let state = &mut self.areas.settings.store;
            if available {
                state.phase = Phase::Confirming;
                state.status = None;
                state.dialog.focus(window, cx);
            } else {
                state.status = Some(Err(Problem::Unavailable));
            }
            cx.notify();
        }
    }

    fn close_restore_defaults(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        let state = &mut self.areas.settings.store;
        if state.phase == Phase::Confirming {
            state.phase = Phase::Idle;
            state.dialog.dismissed(window, cx);
            cx.notify();
        }
    }

    fn confirm_restore_defaults(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        if self.general_settings_visible() && self.areas.settings.store.phase == Phase::Confirming {
            self.close_restore_defaults(window, cx);
            self.write_app_settings(Action::Restore, cx);
        }
    }

    pub(super) fn settings_store_leave(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        self.close_restore_defaults(window, cx);
        let state = &mut self.areas.settings.store;
        state.abandon_chooser();
    }

    fn write_app_settings(&mut self, action: Action, cx: &mut Context<'_, Self>) {
        let available = self.available_app_settings();
        let state = &mut self.areas.settings.store;
        if state.phase != Phase::Idle {
            return;
        }
        if available && let Ok(ticket) = state.tickets.next_ticket() {
            state.phase = Phase::Saving(ticket);
            state.status = None;
            self.command(Command::PreferenceStore(Ask { ticket, action }));
        } else {
            state.status = Some(Err(Problem::Unavailable));
        }
        cx.notify();
    }

    pub(crate) fn app_settings_answer(&mut self, answer: Answer) {
        let state = &mut self.areas.settings.store;
        if state.phase == Phase::Saving(answer.ticket) && state.answer.is_none() {
            state.answer = Some(answer.result);
        }
    }

    pub(super) fn settle_app_settings(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        let state = &mut self.areas.settings.store;
        let Some(answer) = state.answer.take() else {
            return;
        };
        state.phase = Phase::Idle;
        state.status = Some(answer.as_ref().map(|_| ()).map_err(|error| *error));
        if let Ok(next) = answer {
            self.apply_app_settings(*next, window, cx);
        }
    }

    fn apply_app_settings(
        &mut self,
        next: Preferences,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        self.prefs.settings = next;
        self.areas.settings.refused = None;
        match self.language.prepare_saved(self.prefs.settings.language) {
            Ok(words) => self.apply_language(words, window, cx),
            Err(error) => tracing::error!(%error, "could not prepare the saved language"),
        }
        apply_presentation(self, window, cx);
        apply_composer(self, window, cx);
        self.explorer_sorted();
        self.terminal_scrollback(self.prefs.settings.terminal.scrollback, cx);
        crate::areas::shortcuts::preferences_changed(self);
        #[cfg(not(target_arch = "wasm32"))]
        crate::motion::animations(self.prefs.settings.appearance.animations.on(), cx);
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests;
