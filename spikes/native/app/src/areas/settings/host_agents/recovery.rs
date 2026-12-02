//! The recovery editor is local to its host visit. The View owns confirmed
//! policy, validation and write settlement.

mod draw;
mod info;

pub(super) use draw::{card, dialog};

use vessel_app_kit::field::FieldId;
use vessel_app_kit::ui::{Context, Window};
use vessel_app_kit::{DialogState, Editability, TextField};
use vessel_app_link::node_settings::Request;
use vessel_app_view::connection::ConnectionContext;
use vessel_app_view::devices::Ticket;
use vessel_app_view::restart_recovery::{Draft, Settlement, Write};
use vessel_proto::restart::RestartRecovery;

use super::{Shell, State, prompt};

struct Edit {
    field: TextField,
    draft: Draft,
}

/// Host recovery controls require focus restoration on an actual close.
pub(super) struct Ui {
    dialog: DialogState,
    edit: Option<Edit>,
    close_after_save: bool,
    info: info::Tip,
}

impl Ui {
    pub(super) fn new(cx: &mut Context<'_, Shell>) -> Self {
        Self {
            dialog: DialogState::new(cx),
            edit: None,
            close_after_save: false,
            info: info::Tip::new(cx),
        }
    }

    pub(super) fn settle(&mut self, window: &mut Window, cx: &mut Context<'_, Shell>) {
        if self.close_after_save {
            self.dismiss_edit(window, cx);
        }
    }

    pub(super) fn dismiss(&mut self, window: &mut Window, cx: &mut Context<'_, Shell>) {
        self.info.dismiss(window, cx);
        self.dismiss_edit(window, cx);
    }

    fn dismiss_edit(&mut self, window: &mut Window, cx: &mut Context<'_, Shell>) {
        self.close_after_save = false;
        if self.edit.take().is_some() {
            self.dialog.dismissed(window, cx);
        }
    }
}

impl State {
    pub(super) fn recovery_written(
        &mut self,
        ticket: Ticket,
        result: Write,
        cx: &mut Context<'_, Shell>,
    ) {
        let Some(open) = self.open.as_mut() else {
            return;
        };
        let before = open.recovery.policy().map(|policy| policy.enabled);
        let settlement = open.recovery.written(ticket, result);
        if settlement == Settlement::Stale {
            return;
        }
        if before != open.recovery.policy().map(|policy| policy.enabled) {
            open.recovery_turns = open.recovery_turns.saturating_add(1);
        }

        if let Some(edit) = self.recovery.edit.as_mut() {
            if settlement == Settlement::Confirmed {
                self.recovery.close_after_save = true;
            } else if let Some(policy) = open.recovery.policy() {
                edit.field.set_editability(Editability::Editable, cx);
                // A refused write can still have committed. Compare against
                // the read-back without replacing the visible draft.
                edit.draft = Draft::of(policy, &edit.field.text(cx));
            }
        }
    }
}

impl Shell {
    fn recovery_toggle(&mut self, drawn: &ConnectionContext, cx: &mut Context<'_, Self>) {
        if self.host_agents_context().as_ref() != Some(drawn) {
            return;
        }
        let state = &mut self.areas.settings.host_agents;
        let Some(open) = state.open.as_mut().filter(|open| open.context == *drawn) else {
            return;
        };
        if state.recovery.edit.is_some() || state.recovery.info.is_open() {
            return;
        }
        let Ok(ticket) = state.tickets.next_ticket() else {
            return;
        };
        if let Some(patch) = open.recovery.toggle(ticket) {
            self.host_settings_request(drawn.clone(), ticket, Request::SaveRecovery(patch));
            cx.notify();
        }
    }

    fn recovery_edit(
        &mut self,
        drawn: &ConnectionContext,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        if self.host_agents_context().as_ref() != Some(drawn) {
            return;
        }
        let state = &mut self.areas.settings.host_agents;
        let Some(open) = state.open.as_mut().filter(|open| open.context == *drawn) else {
            return;
        };
        let Some(policy) = open.recovery.policy().filter(|policy| policy.enabled) else {
            return;
        };
        if open.recovery.saving() || state.recovery.edit.is_some() || state.recovery.info.is_open()
        {
            return;
        }
        let defaults = RestartRecovery::default();
        let field = prompt::field(
            defaults.prompt.as_str(),
            |shell, source, text, cx| changed(shell, source, &text, cx),
            window,
            cx,
        );
        field.set_text(policy.prompt.as_str(), window, cx);
        state.recovery.dialog.focus(window, cx);
        field.focus(window, cx);
        state.recovery.edit = Some(Edit {
            field,
            draft: Draft::Unchanged,
        });
        open.recovery.clear_refusal();
        cx.notify();
    }

    fn recovery_close(&mut self, source: FieldId, window: &mut Window, cx: &mut Context<'_, Self>) {
        let state = &mut self.areas.settings.host_agents;
        let Some(open) = state.open.as_mut() else {
            return;
        };
        if open.recovery.saving()
            || state
                .recovery
                .edit
                .as_ref()
                .is_none_or(|edit| edit.field.id() != source)
        {
            return;
        }
        open.recovery.clear_refusal();
        state.recovery.dismiss_edit(window, cx);
        cx.notify();
    }

    fn recovery_save(&mut self, source: FieldId, window: &mut Window, cx: &mut Context<'_, Self>) {
        let current = self.host_agents_context();
        let state = &mut self.areas.settings.host_agents;
        let (Some(open), Some(edit)) = (state.open.as_mut(), state.recovery.edit.as_mut()) else {
            return;
        };
        if current.as_ref() != Some(&open.context)
            || edit.field.id() != source
            || open.recovery.saving()
            || state.recovery.close_after_save
        {
            return;
        }
        let Some(policy) = open.recovery.policy() else {
            return;
        };
        let Ok(ticket) = state.tickets.next_ticket() else {
            return;
        };
        let Some(change) = open
            .recovery
            .save(ticket, Draft::of(policy, &edit.field.text(cx)))
        else {
            return;
        };
        edit.field.set_editability(Editability::ReadOnly, cx);
        state.recovery.dialog.focus(window, cx);
        let context = open.context.clone();
        self.host_settings_request(context, ticket, Request::SaveRecovery(change));
        cx.notify();
    }
}

fn changed(shell: &mut Shell, source: FieldId, text: &str, cx: &mut Context<'_, Shell>) {
    let state = &mut shell.areas.settings.host_agents;
    if let Some(open) = &state.open
        && let Some(policy) = open.recovery.policy()
        && let Some(edit) = &mut state.recovery.edit
        && source == edit.field.id()
        && !open.recovery.saving()
    {
        edit.draft = Draft::of(policy, text);
        cx.notify();
    }
}
