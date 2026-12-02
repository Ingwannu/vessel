//! The Workspace actions form edits a registered workspace on its original node.
//! Both headers read saved names from the existing followed registry.

mod form;
pub(in crate::areas::layout) use form::overlay;

use std::cell::Cell;

use crate::{routes::Route, shell::Shell};
use vessel_app_kit::{
    DialogState, Editability, TextField,
    ui::{App, Context, Window},
};
use vessel_app_link::{
    Command,
    workspace::title::{Answer, Request, Target},
};
use vessel_app_view::{layout::RenameTicket, session::check_title, toasts::ToastTone};
use vessel_proto::{SessionTitle, registry::PROJECT_WORKSPACE_REGISTRY};

pub(super) struct State {
    dialog: DialogState,
    edit: Option<Edit>,
    ticket: RenameTicket,
    closed: Cell<bool>,
}

struct Edit {
    target: Target,
    current: Option<SessionTitle>,
    field: TextField,
    pending: Option<Request>,
    failed: bool,
}

impl State {
    pub(super) fn new(cx: &mut App) -> Self {
        Self {
            dialog: DialogState::new(cx),
            edit: None,
            ticket: RenameTicket::ZERO,
            closed: Cell::new(false),
        }
    }
}

pub(super) fn selected(shell: &Shell) -> Option<(Target, Option<&SessionTitle>)> {
    if shell.route != Route::Session {
        return None;
    }
    let open = shell.areas.session.open.as_ref()?;
    let binding = open.binding.as_ref()?;
    let machine = shell
        .fleet
        .machines
        .iter()
        .find(|machine| machine.name == binding.host.as_str())?;
    let connection = machine.connection_context()?;
    if binding.address.node != connection.node()
        || binding.address.session != open.session
        || machine.protocol? < PROJECT_WORKSPACE_REGISTRY?
    {
        return None;
    }
    let (workspace, title) = shell
        .areas
        .labels
        .active_workspace_name(&connection, open.session)?;
    Some((
        Target {
            connection,
            session: open.session,
            workspace,
        },
        title,
    ))
}

fn is_current(shell: &Shell, target: &Target) -> bool {
    selected(shell).is_some_and(|(current, _)| &current == target)
}

pub(crate) fn display_name(shell: &Shell) -> Option<&str> {
    let (_, title) = selected(shell)?;
    title.map(SessionTitle::as_str)
}

impl Shell {
    pub(super) fn open_workspace_title_editor(
        &mut self,
        shown: &Target,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let Some((target, current)) = selected(self).filter(|(target, _)| target == shown) else {
            return;
        };
        let current = current.cloned();
        let limit = self
            .fleet
            .protocol_of(target.connection.machine().as_str())
            .map_or(SessionTitle::LEGACY_MAX_CHARS, SessionTitle::max_chars_for);
        let field = TextField::with_change(
            self.words.layout().workspace_name_field(),
            |shell: &mut Self, text, _window, cx| shell.save_workspace_name(&text, cx),
            |shell: &mut Self, _text, cx| {
                if let Some(edit) = &mut shell.areas.layout.workspace_menu.title.edit {
                    edit.failed = false;
                }
                cx.notify();
            },
            window,
            cx,
        );
        field.set_max_chars(limit, cx);
        field.set_text(
            current.as_ref().map_or("", SessionTitle::as_str),
            window,
            cx,
        );
        let state = &mut self.areas.layout.workspace_menu.title;
        state.dialog.focus(window, cx);
        field.focus(window, cx);
        field.select_all(window, cx);
        state.edit = Some(Edit {
            target,
            current,
            field,
            pending: None,
            failed: false,
        });
        cx.notify();
    }

    pub(crate) fn workspace_title_departing(&mut self) {
        let state = &mut self.areas.layout.workspace_menu.title;
        if state.edit.take().is_some() {
            state.closed.set(true);
        }
    }

    fn save_workspace_name(&mut self, text: &str, cx: &mut Context<'_, Self>) {
        if let Ok(title) = check_title(text) {
            self.submit_workspace_name(Some(title), cx);
        }
    }

    fn press_workspace_name_save(&mut self, cx: &mut Context<'_, Self>) {
        if let Some(edit) = &self.areas.layout.workspace_menu.title.edit {
            self.save_workspace_name(&edit.field.text(cx), cx);
        }
    }

    fn submit_workspace_name(&mut self, title: Option<SessionTitle>, cx: &mut Context<'_, Self>) {
        let state = &self.areas.layout.workspace_menu.title;
        let Some(edit) = state.edit.as_ref() else {
            return;
        };
        if edit.pending.is_some() || edit.current == title || !is_current(self, &edit.target) {
            return;
        }
        let Ok(ticket) = state.ticket.next() else {
            return;
        };
        let request = Request {
            ticket,
            target: edit.target.clone(),
            title,
        };
        let state = &mut self.areas.layout.workspace_menu.title;
        state.ticket = ticket;
        if let Some(edit) = &mut state.edit {
            edit.pending = Some(request.clone());
            edit.failed = false;
            edit.field.set_editability(Editability::ReadOnly, cx);
        }
        self.command(Command::WorkspaceTitle(request));
        cx.notify();
    }

    pub(crate) fn workspace_title_answer(&mut self, answer: &Answer, cx: &mut Context<'_, Self>) {
        let active = is_current(self, &answer.request.target);
        let state = &mut self.areas.layout.workspace_menu.title;
        let Some(edit) = state
            .edit
            .as_mut()
            .filter(|edit| edit.pending.as_ref() == Some(&answer.request))
        else {
            return;
        };
        if !active || answer.confirmed() {
            state.edit = None;
            state.closed.set(true);
            if active {
                self.toast(
                    self.words.layout().workspace_name_saved(),
                    ToastTone::Ok,
                    cx,
                );
            }
        } else {
            edit.pending = None;
            edit.failed = true;
            edit.field.set_editability(Editability::Editable, cx);
        }
        cx.notify();
    }

    fn cancel_workspace_name(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        let state = &mut self.areas.layout.workspace_menu.title;
        if state
            .edit
            .as_ref()
            .is_some_and(|edit| edit.pending.is_none())
        {
            state.edit = None;
            state.dialog.dismissed(window, cx);
            cx.notify();
        }
    }
}

#[cfg(test)]
mod tests;
