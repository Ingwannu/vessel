//! Shared Add Project sheet for the sidebar, composer, and Settings.
//! The view owns form state and row ordering. This controller admits
//! host replies, launches the existing mutations, and opens the result
//! when a window is available. See docs/plans/wp-add-project-flow.md.

mod browse;
mod calls;
mod render;
mod repositories;
mod search;
mod tabs;

pub(crate) use render::render;
#[cfg(test)]
#[cfg(not(target_arch = "wasm32"))]
mod tests;

use std::collections::HashMap;

use gpui::{ScrollHandle, Task};
use vessel_app_kit::command::CommandKey;
use vessel_app_kit::focus::ReturnFocus;
use vessel_app_kit::ui::{Context, Window};
use vessel_app_kit::{Editability, TextField};
use vessel_app_link::workspace::{Ask, ProjectAsk, ProjectFlowTicket};
use vessel_app_view::connection::ConnectionContext;
use vessel_app_view::workspace::add_flow::model::{
    Direction, Flow, Machine, PageId, move_selection,
};
use vessel_app_view::workspace::add_flow::options::Method;
use vessel_app_view::workspace::add_flow::repositories::can_search;
use vessel_app_view::workspace::add_flow::rows::RowAction;
use vessel_app_view::workspace::file_ticket::FileTickets;
use vessel_app_view::workspace::projects::ProjectsView;
use vessel_proto::registry::PROJECT_DIRECTORY_PROTOCOL;
use vessel_proto::workspace::GitSupport;
use vessel_proto::{NodeId, ProjectId, ProtocolVersion};

use crate::routes::Route;
use crate::shell::Shell;

/// One `folder.suggest` answer and what it was asked for.
#[derive(Debug, Clone)]
pub(super) struct Folders {
    machine: String,
    query: String,
    /// The folders and their `~` forms; `None` when the search failed.
    found: Option<Vec<(String, String)>>,
}

/// The open sheet.
pub(super) struct Open {
    flow: Flow,
    preferred: Option<String>,
    tabbed: bool,
    tabs: tabs::Tabs,
    folders: HashMap<PageId, Folders>,
    repositories: Option<repositories::Repositories>,
    /// Physical connection selected by the page, if the host is online.
    host: Option<ConnectionContext>,
    search: Option<ProjectFlowTicket>,
    submission: Option<ProjectFlowTicket>,
    /// Dropping this cancels a typed query when leaving the page.
    debounce: Option<Task<()>>,
    directory: Option<vessel_app_view::workspace::file_ticket::FileTicket>,
}

/// What a success leads to, on the next frame (it needs the window).
#[derive(Debug, Clone, PartialEq, Eq)]
enum After {
    /// A new chat in the project.
    Chat { machine: String, project: ProjectId },
    /// Settings > Projects on the machine (a clone's progress).
    Projects(String),
}

/// A submission still settling on its originating node, even after Back.
struct PendingProject {
    host: ConnectionContext,
    clone: Option<ProjectId>,
}

/// The sheet's state.
pub(crate) struct AddFlowSheet {
    open: Option<Open>,
    requests: ProjectFlowTicket,
    pending: HashMap<ProjectFlowTicket, PendingProject>,
    field: TextField,
    location: TextField,
    scroll: ScrollHandle,
    prior: ReturnFocus,
    /// Where the last clone on each machine went (Paseo's
    /// `lastCloneParentByHost`, for the app's life).
    last_clone_parent: HashMap<NodeId, String>,
    after: Option<After>,
    /// The nodes that run on this computer (the link's `ThisComputer`):
    /// Browse is offered on their machines.
    this_computer: Vec<NodeId>,
    /// The folder chooser is open (Paseo's `browseInFlightRef`).
    browsing: bool,
    directory_tickets: FileTickets,
}

impl AddFlowSheet {
    pub(super) fn new(window: &mut Window, cx: &mut Context<'_, Shell>) -> Self {
        Self {
            open: None,
            requests: ProjectFlowTicket::default(),
            pending: HashMap::new(),
            field: TextField::with_change(
                "",
                |_shell: &mut Shell, _text, _window, _cx| {},
                Shell::add_flow_typed,
                window,
                cx,
            ),
            location: TextField::with_change(
                "",
                |_shell: &mut Shell, _text, _window, _cx| {},
                Shell::add_flow_location_typed,
                window,
                cx,
            ),
            scroll: ScrollHandle::new(),
            prior: ReturnFocus::default(),
            last_clone_parent: HashMap::new(),
            after: None,
            this_computer: Vec::new(),
            browsing: false,
            directory_tickets: FileTickets::default(),
        }
    }

    /// Whether the sheet is open.
    #[cfg(test)]
    pub(crate) const fn is_open(&self) -> bool {
        self.open.is_some()
    }
}

/// A machine that reads `project.create_directory` and `~` (ADR 0113).
fn reads_tilde(protocol: Option<ProtocolVersion>) -> bool {
    matches!((protocol, PROJECT_DIRECTORY_PROTOCOL), (Some(speaks), Some(needs)) if speaks >= needs)
}

/// Whether a machine's Git can clone: its list says Git is there and new
/// enough; a machine not read yet may (the page's rule).
fn can_clone(view: Option<&ProjectsView>) -> bool {
    view.and_then(ProjectsView::list)
        .is_none_or(|list| matches!(list.git, GitSupport::Found { .. }))
}

impl Open {
    fn show_page(&mut self, host: Option<ConnectionContext>) {
        if self.host != host {
            self.folders.clear();
            self.repositories = None;
            self.flow.clear_selection();
            self.tabs.clear_cached_selection();
        }
        self.host = host;
        self.search = None;
        self.submission = None;
        self.debounce = None;
    }
}

impl Shell {
    fn add_flow_ask(&self, ask: ProjectAsk) {
        if let Some(host) = self.add_flow_host() {
            let machine = host.machine().as_str().to_owned();
            self.ask(&machine, Ask::ProjectFlow { host, ask });
        }
    }

    fn add_flow_host(&self) -> Option<ConnectionContext> {
        let open = self.areas.workspace.add_flow.open.as_ref()?;
        let machine = open.flow.page().kind.machine()?;
        self.add_flow_connection(machine)
    }

    fn add_flow_connection(&self, machine: &str) -> Option<ConnectionContext> {
        self.fleet
            .online()
            .find(|online| online.name == machine)?
            .connection_context()
    }

    fn add_flow_machines(&self) -> Vec<Machine> {
        self.fleet
            .online()
            .map(|machine| Machine {
                name: machine.name.clone(),
                label: machine.name.clone(),
                can_add_project: true,
                can_browse: self.on_this_computer(machine.node),
                can_clone: can_clone(self.areas.workspace.projects.get(&machine.name)),
                can_search_github: can_search(machine.protocol),
                can_create_directory: reads_tilde(machine.protocol),
            })
            .collect()
    }

    fn protocol_of(&self, machine: &str) -> Option<ProtocolVersion> {
        self.fleet
            .online()
            .find(|known| known.name == machine)
            .and_then(|known| known.protocol)
    }

    /// Open Existing on the preferred connected host, or the first connected host.
    pub(crate) fn open_add_flow(
        &mut self,
        preferred: Option<String>,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        self.open_add_flow_with_navigation(preferred, true, window, cx);
    }

    #[cfg(test)]
    fn open_add_flow_methods(
        &mut self,
        preferred: Option<String>,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        // Controller-only fixtures can still reach their original method
        // selection. The real entry points exercise the current tabs.
        self.open_add_flow_with_navigation(preferred, false, window, cx);
    }

    fn open_add_flow_with_navigation(
        &mut self,
        preferred: Option<String>,
        tabbed: bool,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let machines = self.add_flow_machines();
        let initial = preferred
            .as_deref()
            .filter(|name| machines.iter().any(|machine| machine.name == *name))
            .or_else(|| {
                if tabbed {
                    machines.first().map(|machine| machine.name.as_str())
                } else {
                    None
                }
            })
            .map(str::to_owned);
        let flow = Flow::open(machines, initial.as_deref());
        let sheet = &mut self.areas.workspace.add_flow;
        if sheet.open.is_none() {
            sheet.prior.remember(window, cx);
        }
        let mut open = Open {
            flow,
            preferred,
            tabbed,
            tabs: tabs::Tabs::default(),
            folders: HashMap::new(),
            repositories: None,
            host: None,
            search: None,
            submission: None,
            debounce: None,
            directory: None,
        };
        if tabbed && let Some(machine) = open.flow.machine().map(|machine| machine.name.clone()) {
            let parent = self.add_flow_tab_parent(&machine);
            open.tabs.switch_host(&mut open.flow, &machine, &parent);
        }
        self.areas.workspace.add_flow.open = Some(open);
        self.add_flow_shown(window, cx);
    }

    /// Close the sheet; the keys go back where they were.
    pub(crate) fn close_add_flow(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        let sheet = &mut self.areas.workspace.add_flow;
        if sheet.open.take().is_none() {
            return;
        }
        sheet.field.set_editability(Editability::Editable, cx);
        sheet.field.clear(window, cx);
        sheet.location.set_editability(Editability::Editable, cx);
        let field = sheet.field.focus_handle(cx);
        let location = sheet.location.focus_handle(cx);
        let owner = if location.is_focused(window) {
            location
        } else {
            field
        };
        sheet.prior.restore_if_owned(&owner, window, cx);
        cx.notify();
    }

    /// The language changed: the field's placeholder in the new words, its
    /// text kept.
    pub(crate) fn refresh_add_flow_words(&self, window: &mut Window, cx: &mut Context<'_, Self>) {
        let sheet = &self.areas.workspace.add_flow;
        if let Some(open) = &sheet.open {
            let words = self.t.lang.add_flow();
            let page = open.flow.page().kind.id();
            let placeholder = words.placeholder(page);
            sheet
                .field
                .set_placeholder(placeholder.unwrap_or_default(), window, cx);
            let name = placeholder.unwrap_or_else(|| words.page_title(page));
            sheet.field.set_accessible_label(name, cx);
        }
    }

    /// Machines connected or left: while the machine page is the only
    /// page, it skips to the preferred or only one (the method page's field
    /// is hidden, so the field needs no new text).
    pub(super) fn add_flow_fleet(&mut self, cx: &mut Context<'_, Self>) {
        let host = self.add_flow_host();
        let machines = self.add_flow_machines();
        let sheet = &mut self.areas.workspace.add_flow;
        if let Some(open) = &mut sheet.open {
            if open.tabbed && open.tabs.current.is_none() {
                open.flow.machines = machines;
            } else {
                open.flow.set_machines(machines, open.preferred.as_deref());
            }
            if host != open.host {
                if open.submission.is_some() || open.directory.take().is_some() {
                    let page = open.flow.page().kind.id();
                    let words = self.t.lang.add_flow();
                    let error = match page {
                        PageId::GithubLocation | PageId::GithubSearch => words.cannot_clone,
                        PageId::NewDirectoryName => words.cannot_create,
                        PageId::Host
                        | PageId::Method
                        | PageId::DirectorySearch
                        | PageId::NewDirectoryParent => words.cannot_add,
                    };
                    open.flow.fail(page, error.to_owned());
                    sheet.field.set_editability(Editability::Editable, cx);
                    sheet.location.set_editability(Editability::Editable, cx);
                }
                open.show_page(host);
                self.add_flow_search();
            }
        }
    }

    fn add_flow_key(&mut self, key: CommandKey, window: &mut Window, cx: &mut Context<'_, Self>) {
        match key {
            CommandKey::Up | CommandKey::Down => {
                let (rows, leading, active) = render::action_rows(self);
                let Some(open) = &mut self.areas.workspace.add_flow.open else {
                    return;
                };
                if rows.is_empty() {
                    return;
                }
                let selectable: Vec<bool> = rows.iter().map(|row| !row.disabled).collect();

                let direction = if key == CommandKey::Down {
                    Direction::Next
                } else {
                    Direction::Previous
                };
                let from = active.unwrap_or(match direction {
                    Direction::Next => rows.len().saturating_sub(1),
                    Direction::Previous => 0,
                });
                let next = move_selection(from, &selectable, direction);
                if let Some(row) = rows.get(next) {
                    open.flow.select_row(next, row.id.clone());
                }
                self.areas
                    .workspace
                    .add_flow
                    .scroll
                    .scroll_to_item(next.saturating_add(leading));
                cx.notify();
            }
            CommandKey::Enter => self.add_flow_primary(window, cx),
            CommandKey::Escape => {
                if self
                    .areas
                    .workspace
                    .add_flow
                    .open
                    .as_ref()
                    .is_some_and(|open| open.tabbed)
                {
                    self.close_add_flow(window, cx);
                } else {
                    self.add_flow_back(window, cx);
                }
            }
        }
    }

    /// One page back; the first page closes the sheet.
    fn add_flow_back(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        let went = self
            .areas
            .workspace
            .add_flow
            .open
            .as_mut()
            .is_some_and(|open| open.flow.back());
        if went {
            self.add_flow_shown(window, cx);
        } else {
            self.close_add_flow(window, cx);
        }
    }

    /// A row chosen, by Enter or a click.
    fn add_flow_choose(
        &mut self,
        action: RowAction,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        if let RowAction::Machine(name) = &action
            && self
                .areas
                .workspace
                .add_flow
                .open
                .as_ref()
                .is_some_and(|open| open.tabbed)
        {
            self.add_flow_switch_host(name, window, cx);
            return;
        }
        let Some(open) = &mut self.areas.workspace.add_flow.open else {
            return;
        };
        if open.flow.page().submitting {
            return;
        }
        let machine = open.flow.page().kind.machine().map(str::to_owned);
        match (action, machine) {
            (RowAction::Machine(name), _) => open.flow.choose_machine(&name),
            (RowAction::AddMachine, _) => {
                self.close_add_flow(window, cx);
                self.go(Route::Pair, window, cx);
                return;
            }
            (RowAction::Method(method), Some(machine)) => match method {
                Method::DirectorySearch => open.flow.open_directory_search(&machine),
                Method::Github => open.flow.open_github_search(&machine),
                Method::NewDirectory => open.flow.open_new_directory_parent(&machine),
                Method::Browse => {
                    self.add_flow_browse(&machine, cx);
                    return;
                }
            },
            (RowAction::Repository(repository), Some(machine)) => {
                open.flow.open_github_location(&machine, repository);
            }
            (RowAction::Parent(parent), Some(machine)) => {
                open.flow.open_new_directory_name(&machine, &parent);
            }
            (RowAction::AddPath(path), Some(_)) => {
                self.add_flow_register_directory(PageId::DirectorySearch, path.into(), cx);
                cx.notify();
                return;
            }
            (RowAction::Clone(parent), Some(_)) => {
                self.add_flow_clone(parent, cx);
                return;
            }
            (
                RowAction::Method(_)
                | RowAction::Repository(_)
                | RowAction::Parent(_)
                | RowAction::AddPath(_)
                | RowAction::Clone(_),
                None,
            ) => return,
        }
        self.add_flow_shown(window, cx);
    }
}
