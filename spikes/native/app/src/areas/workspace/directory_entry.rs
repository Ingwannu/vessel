//! A workspace can be selected and inspected before it has any sessions.

use std::path::PathBuf;

use vessel_app_kit::theme::spacing;
use vessel_app_kit::ui::{
    AnyElement, Context, InteractiveElement as _, IntoElement as _, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, Window, div, px,
};
use vessel_app_kit::{TextField, Tokens, Type, TypeExt as _, button};
use vessel_app_link::workspace::{
    Ask,
    directory::{Answer, Ask as DirectoryAsk, Operation},
};
use vessel_app_view::{
    connection::ConnectionContext,
    sessions::SessionAddress,
    workspace::{
        file_ticket::{FileTicket, FileTickets},
        problem::Problem,
    },
};
use vessel_proto::{
    ProtocolVersion, WorkspaceId,
    registry::{
        OPEN_PROJECT_WORKSPACE_PROTOCOL, PROJECT_WORKSPACE_REGISTRY, RegistrySnapshot,
        WORKSPACE_RESTORE_PROTOCOL, WorkspaceDescriptor, WorkspaceLifecycle, WorkspaceResource,
        WorkspaceVisibility,
    },
};

use crate::{routes::Route, shell::Shell};

// Keep the directory inset between the ordinary page and wide panel gutters.
const DIRECTORY_INSET: f32 = 20.0;

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests;
mod words;
pub(super) use words::Words;

pub(super) struct Entry {
    field: TextField,
    context: Option<ConnectionContext>,
    registry: Option<RegistrySnapshot>,
    selected: Option<WorkspaceId>,
    tickets: FileTickets,
    pending: Option<FileTicket>,
    reinspect: bool,
    fault: Option<Problem>,
}

impl Entry {
    pub(super) fn new(window: &mut Window, cx: &mut Context<'_, Shell>) -> Self {
        Self {
            field: TextField::new(
                "",
                |shell: &mut Shell, _, _, cx| shell.open_directory_from_field(cx),
                window,
                cx,
            ),
            context: None,
            registry: None,
            selected: None,
            tickets: FileTickets::default(),
            pending: None,
            reinspect: false,
            fault: None,
        }
    }

    fn selected(&self) -> Option<&WorkspaceDescriptor> {
        let id = self.selected?;
        self.registry
            .as_ref()?
            .workspaces
            .iter()
            .find(|row| row.id == id)
    }

    fn admitted(&self, shell: &Shell) -> bool {
        self.context.as_ref().is_some_and(|context| {
            shell
                .directory_connection(context.machine().as_str())
                .as_ref()
                == Some(context)
        })
    }
}

impl Shell {
    fn directory_connection(&self, machine: &str) -> Option<ConnectionContext> {
        self.fleet
            .online()
            .find(|host| host.name == machine)?
            .connection_context()
    }

    pub(super) fn directory_offers(
        &self,
        context: &ConnectionContext,
        since: Option<ProtocolVersion>,
    ) -> bool {
        self.fleet
            .online()
            .find(|host| host.connection_context().as_ref() == Some(context))
            .and_then(|host| host.protocol)
            .zip(since)
            .is_some_and(|(connected, needed)| connected >= needed)
    }

    pub(super) fn offers_workspace_registry(&self, machine: &str) -> bool {
        self.directory_connection(machine)
            .is_some_and(|context| self.directory_offers(&context, PROJECT_WORKSPACE_REGISTRY))
    }

    pub(super) fn open_workspace_directory_panel(
        &mut self,
        machine: &str,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let Some(context) = self.directory_connection(machine) else {
            return;
        };
        if !self.directory_offers(&context, PROJECT_WORKSPACE_REGISTRY) {
            return;
        }
        let entry = &mut self.areas.workspace.directory_entry;
        entry.context = Some(context);
        entry.selected = None;
        entry.registry = None;
        entry.pending = None;
        entry.fault = None;
        entry.reinspect = false;
        let words = Words::for_shell(self);
        let field = &self.areas.workspace.directory_entry.field;
        field.set_placeholder(words.directory, window, cx);
        field.set_accessible_label(words.directory, cx);
        field.clear(window, cx);
        self.go(Route::Workspace, window, cx);
        self.inspect_directory(cx);
    }

    fn inspect_directory(&mut self, cx: &mut Context<'_, Self>) {
        self.send_directory(Operation::Inspect, cx);
    }

    fn open_directory_from_field(&mut self, cx: &mut Context<'_, Self>) {
        let entry = &self.areas.workspace.directory_entry;
        let Some(context) = &entry.context else {
            return;
        };
        if !self.directory_offers(context, OPEN_PROJECT_WORKSPACE_PROTOCOL) {
            return;
        }
        let path = entry.field.text(cx);
        if !path.trim().is_empty() {
            self.send_directory(Operation::Open(PathBuf::from(path.trim())), cx);
        }
    }

    fn restore_directory(&mut self, cx: &mut Context<'_, Self>) {
        let entry = &self.areas.workspace.directory_entry;
        let Some(context) = &entry.context else {
            return;
        };
        let Some(archived) = entry.selected() else {
            return;
        };
        if !entry.reinspect
            && self.directory_offers(context, WORKSPACE_RESTORE_PROTOCOL)
            && matches!(archived.lifecycle, WorkspaceLifecycle::Archived { .. })
        {
            self.send_directory(
                Operation::Restore {
                    workspace: archived.id,
                    expected: archived.revision,
                },
                cx,
            );
        }
    }

    fn send_directory(&mut self, operation: Operation, cx: &mut Context<'_, Self>) {
        let entry = &self.areas.workspace.directory_entry;
        if self.route != Route::Workspace || !entry.admitted(self) || entry.pending.is_some() {
            return;
        }
        let entry = &mut self.areas.workspace.directory_entry;
        let Some(context) = entry.context.clone() else {
            return;
        };
        let Ok(ticket) = entry.tickets.issue() else {
            return;
        };
        entry.pending = Some(ticket);
        if matches!(operation, Operation::Restore { .. }) {
            entry.reinspect = true;
        }
        let machine = context.machine().as_str().to_owned();
        self.ask(
            &machine,
            Ask::Directory(DirectoryAsk {
                context,
                ticket,
                operation,
            }),
        );
        cx.notify();
    }

    pub(super) fn directory_answered(&mut self, answer: Answer, cx: &mut Context<'_, Self>) {
        let entry = &self.areas.workspace.directory_entry;
        if self.route != Route::Workspace
            || entry.pending != Some(answer.ticket)
            || entry.context.as_ref() != Some(&answer.context)
            || !entry.admitted(self)
        {
            return;
        }
        let entry = &mut self.areas.workspace.directory_entry;
        entry.pending = None;
        match answer.result {
            Ok(opened) => {
                entry.selected = opened.selected.or(entry.selected);
                entry.registry = Some(opened.registry);
                entry.fault = None;
                entry.reinspect = false;
            }
            Err(problem) => entry.fault = Some(problem),
        }
        cx.notify();
    }
}

pub(crate) fn render(shell: &Shell, tokens: &Tokens, cx: &mut Context<'_, Shell>) -> AnyElement {
    let entry = &shell.areas.workspace.directory_entry;
    let words = Words::for_shell(shell);
    let mut page = div()
        .id("workspace-directory")
        .debug_selector(|| "workspace-directory".to_owned())
        .size_full()
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .gap(px(spacing::S3))
        .p(px(DIRECTORY_INSET))
        .child(div().type_(Type::Body).child(words.workspaces))
        .child(
            button("workspace-directory-back", words.projects, false, tokens).on_click(
                cx.listener(|shell, _, window, cx| {
                    shell.open_settings(
                        Some(vessel_app_view::settings::Section::Projects),
                        window,
                        cx,
                    );
                }),
            ),
        );
    let Some(context) = entry.context.as_ref().filter(|_| entry.admitted(shell)) else {
        return page.child(words.retired).into_any_element();
    };
    if let Some(problem) = &entry.fault {
        page = page.child(vessel_app_kit::flow_sheet::flow_error(
            shell.words().problem(problem),
            tokens,
        ));
    }
    if entry.pending.is_some() {
        page = page.child(words.waiting);
    } else {
        page = page.child(
            button("workspace-directory-refresh", words.refresh, false, tokens)
                .debug_selector(|| "workspace-directory-refresh".to_owned())
                .on_click(cx.listener(|shell, _, _, cx| shell.inspect_directory(cx))),
        );
    }
    if let Some(workspace) = entry.selected() {
        return page
            .child(workspace_panel(
                shell, context, workspace, words, tokens, cx,
            ))
            .into_any_element();
    }
    if shell.directory_offers(context, OPEN_PROJECT_WORKSPACE_PROTOCOL) && entry.pending.is_none() {
        page = page
            .child(
                div()
                    .debug_selector(|| "workspace-directory-field".to_owned())
                    .child(entry.field.element(tokens, false, cx)),
            )
            .child(
                button("workspace-directory-open", words.open, true, tokens)
                    .on_click(cx.listener(|shell, _, _, cx| shell.open_directory_from_field(cx))),
            );
    } else if !shell.directory_offers(context, OPEN_PROJECT_WORKSPACE_PROTOCOL) {
        page = page.child(words.older);
    }
    if let Some(registry) = &entry.registry {
        for row in registry
            .workspaces
            .iter()
            .filter(|row| row.visibility == WorkspaceVisibility::Foreground)
        {
            let title = workspace_title(shell, context, row);
            let id = row.id;
            page = page.child(
                button(format!("workspace-directory-{id}"), title, false, tokens)
                    .debug_selector(|| format!("workspace-directory-{id}"))
                    .on_click(cx.listener(move |shell, _, _, cx| {
                        let entry = &mut shell.areas.workspace.directory_entry;
                        if entry.pending.is_none() {
                            entry.selected = Some(id);
                            cx.notify();
                        }
                    })),
            );
        }
    }
    page.into_any_element()
}

fn workspace_title(
    shell: &Shell,
    context: &ConnectionContext,
    row: &WorkspaceDescriptor,
) -> String {
    let identity = shell
        .areas
        .workspace
        .projects
        .get(context.machine().as_str())
        .and_then(|view| view.project(&row.project))
        .and_then(|project| project.directory_identity.as_ref());
    row.title.as_ref().map_or_else(
        || identity.unwrap_or(&row.path).display().to_string(),
        ToString::to_string,
    )
}

fn workspace_panel(
    shell: &Shell,
    context: &ConnectionContext,
    workspace: &WorkspaceDescriptor,
    words: &Words,
    tokens: &Tokens,
    cx: &mut Context<'_, Shell>,
) -> AnyElement {
    let entry = &shell.areas.workspace.directory_entry;
    let panel = div()
        .flex()
        .flex_col()
        .gap(px(spacing::S2))
        .child(
            div()
                .type_(Type::Body)
                .child(workspace_title(shell, context, workspace)),
        )
        .child(
            div()
                .type_(Type::Meta)
                .child(workspace.path.display().to_string()),
        )
        .child(
            button("workspace-directory-list", words.workspaces, false, tokens).on_click(
                cx.listener(|shell, _, _, cx| {
                    let entry = &mut shell.areas.workspace.directory_entry;
                    if entry.pending.is_none() {
                        entry.selected = None;
                        cx.notify();
                    }
                }),
            ),
        );
    match workspace.lifecycle {
        WorkspaceLifecycle::Archived { .. } => {
            let mut panel = panel.child(words.archived);
            if shell.directory_offers(context, WORKSPACE_RESTORE_PROTOCOL)
                && !entry.reinspect
                && entry.pending.is_none()
            {
                panel = panel.child(
                    button("workspace-directory-restore", words.restore, true, tokens)
                        .debug_selector(|| "workspace-directory-restore".to_owned())
                        .on_click(cx.listener(|shell, _, _, cx| shell.restore_directory(cx))),
                );
            }
            panel.into_any_element()
        }
        WorkspaceLifecycle::Active => {
            active_members(shell, panel, context, workspace.id, words, tokens, cx)
        }
        WorkspaceLifecycle::Archiving { .. } | WorkspaceLifecycle::Restoring { .. } => {
            panel.child(words.waiting).into_any_element()
        }
    }
}

fn active_members(
    shell: &Shell,
    mut panel: vessel_app_kit::ui::Div,
    context: &ConnectionContext,
    workspace: WorkspaceId,
    words: &Words,
    tokens: &Tokens,
    cx: &mut Context<'_, Shell>,
) -> AnyElement {
    let mut empty = true;
    let entry = &shell.areas.workspace.directory_entry;
    for member in entry
        .registry
        .iter()
        .flat_map(|snapshot| &snapshot.memberships)
    {
        let WorkspaceResource::Session { session } = member.resource else {
            continue;
        };
        if member.workspace != workspace {
            continue;
        }
        empty = false;
        let label = shell
            .fleet
            .online()
            .find(|host| host.name == context.machine().as_str())
            .and_then(|host| host.sessions.iter().find(|card| card.session == session))
            .map_or_else(|| session.to_string(), |card| card.title.clone());
        let address = SessionAddress {
            node: context.node(),
            session,
        };
        panel = panel.child(
            button(
                format!("workspace-directory-session-{session}"),
                label,
                false,
                tokens,
            )
            .on_click(cx.listener(move |shell, _, _, cx| {
                if shell.areas.workspace.directory_entry.admitted(shell) {
                    shell.open_session_address(address, cx);
                }
            })),
        );
    }
    if empty {
        panel = panel.child(words.empty);
    }
    panel.into_any_element()
}
