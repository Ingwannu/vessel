//! The private editor only holds a draft while its Agents page owns the host.

mod draw;

pub(in crate::areas::settings) use draw::dialog;
pub(super) use draw::{card, enabled, feedback, forbidden};

use vessel_app_kit::field::FieldId;
use vessel_app_kit::ui::{Context, Window};
use vessel_app_kit::{Editability, FormMinimum, FormTextareaPresentation, TextField};
use vessel_app_link::node_settings::Request;
use vessel_app_view::devices::Ticket;
use vessel_app_view::host_prompt::{Form, SavedPrompt};
use vessel_app_view::idle_release::Problem;
use vessel_app_view::localization::Translator;

use super::{Shell, State};

pub(super) enum Editor {
    Reading(Ticket),
    Failed(Problem),
    Loaded(SavedPrompt),
    Editing(Edit),
    Kept,
}

pub(super) struct Edit {
    model: Form,
    field: TextField,
}

impl State {
    pub(super) fn prompt_read(&mut self, ticket: Ticket, result: Result<SavedPrompt, Problem>) {
        if matches!(self.prompt, Some(Editor::Reading(pending)) if pending == ticket) {
            self.prompt = Some(result.map_or_else(Editor::Failed, Editor::Loaded));
        }
    }

    pub(super) fn prompt_saved(
        &mut self,
        ticket: Ticket,
        result: Result<(), Problem>,
        cx: &mut Context<'_, Shell>,
    ) {
        if let Some(Editor::Editing(edit)) = &mut self.prompt {
            if edit.model.answered(ticket, result) {
                self.prompt = Some(Editor::Kept);
            } else if !edit.model.saving() {
                edit.field.set_editability(Editability::Editable, cx);
            }
        }
    }

    // The async event has no window. Install text and focus only after
    // the next frame has rechecked the selected host and page.
    pub(super) fn settle_prompt(
        &mut self,
        words: &Translator,
        window: &mut Window,
        cx: &mut Context<'_, Shell>,
    ) {
        if matches!(self.prompt, Some(Editor::Kept)) {
            self.discard_prompt(window, cx);
        } else if matches!(self.prompt, Some(Editor::Loaded(_)))
            && let Some(Editor::Loaded(kept)) = self.prompt.take()
        {
            let words = words.host_agents();
            let field = field(
                words.prompt_placeholder(),
                |shell, source, text, cx| changed(shell, source, &text, cx),
                window,
                cx,
            );
            field.set_text(kept.text(), window, cx);
            field.focus(window, cx);
            self.prompt = Some(Editor::Editing(Edit {
                model: Form::new(kept),
                field,
            }));
        }
    }

    pub(super) fn discard_prompt(&mut self, window: &mut Window, cx: &mut Context<'_, Shell>) {
        if self.prompt.take().is_some() {
            self.prompt_dialog.dismissed(window, cx);
        }
    }
}

impl Shell {
    fn host_prompt_open(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        let context = self.host_agents_context();
        let state = &mut self.areas.settings.host_agents;
        let Some(open) = state.open.as_ref().filter(|open| {
            context.as_ref() == Some(&open.context) && open.page.supports_prompt(open.protocol)
        }) else {
            return;
        };
        if state.prompt.is_some() {
            return;
        }
        let Ok(ticket) = state.tickets.next_ticket() else {
            return;
        };
        let context = open.context.clone();
        state.prompt = Some(Editor::Reading(ticket));
        state.prompt_dialog.focus(window, cx);
        self.host_settings_request(context, ticket, Request::ReadPrompt);
        cx.notify();
    }

    fn host_prompt_close(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        let state = &mut self.areas.settings.host_agents;
        if matches!(&state.prompt, Some(Editor::Editing(edit)) if edit.model.saving()) {
            return;
        }
        state.discard_prompt(window, cx);
        cx.notify();
    }

    fn host_prompt_reset(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        let state = &mut self.areas.settings.host_agents;
        if let Some(Editor::Editing(edit)) = &mut state.prompt
            && let Some(kept) = edit.model.reset()
        {
            edit.field.set_text(kept, window, cx);
            cx.notify();
        }
    }

    fn host_prompt_save(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        let context = self.host_agents_context();
        let state = &mut self.areas.settings.host_agents;
        let (Some(open), Some(Editor::Editing(edit))) = (&state.open, &mut state.prompt) else {
            return;
        };
        if context.as_ref() != Some(&open.context) || !open.page.supports_prompt(open.protocol) {
            return;
        }
        let Ok(ticket) = state.tickets.next_ticket() else {
            return;
        };
        // Re-read the input at the action boundary, including its latest commit.
        edit.model.edit(&edit.field.text(cx));
        let Some(prompt) = edit.model.save(ticket) else {
            cx.notify();
            return;
        };
        edit.field.set_editability(Editability::ReadOnly, cx);
        state.prompt_dialog.focus(window, cx);
        let context = open.context.clone();
        self.host_settings_request(context, ticket, Request::SavePrompt(prompt));
        cx.notify();
    }
}

// Both Agents editors use the same multiline form. Their draft and write
// policies differ, so the source-identified callback stays with each editor.
pub(super) fn field(
    placeholder: &str,
    changed: fn(&mut Shell, FieldId, String, &mut Context<'_, Shell>),
    window: &mut Window,
    cx: &mut Context<'_, Shell>,
) -> TextField {
    TextField::form_multiline_with_source_presentation(
        placeholder,
        submitted,
        changed,
        FormTextareaPresentation::Md,
        FormMinimum::Expanded,
        window,
        cx,
    )
}

fn submitted(
    _shell: &mut Shell,
    _source: FieldId,
    _text: String,
    _window: &mut Window,
    _cx: &mut Context<'_, Shell>,
) {
    // Explicit Save matches the page. Plain Enter inserts a line.
}

fn changed(shell: &mut Shell, source: FieldId, text: &str, cx: &mut Context<'_, Shell>) {
    if let Some(Editor::Editing(edit)) = &mut shell.areas.settings.host_agents.prompt
        && source == edit.field.id()
    {
        edit.model.edit(text);
        cx.notify();
    }
}
