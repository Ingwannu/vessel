//! The sheet's calls and their answers (split from `add_flow.rs` for the
//! file budget): a clone into the chosen parent, a new directory after
//! Paseo's name check, the node's answer said on its page or the sheet
//! closed on success, and the move a success asks for once a frame has the
//! window.

use vessel_app_kit::Editability;
use vessel_app_kit::ui::{Context, Window};
use vessel_app_link::workspace::{Ask, Form, ProjectAsk, ProjectFlowTicket};
use vessel_app_view::connection::ConnectionContext;
use vessel_app_view::workspace::add_flow::model::{PageId, PageKind, Repository};
use vessel_app_view::workspace::add_flow::options::clone_remote;
use vessel_app_view::workspace::file_ticket::FileTicket;
use vessel_app_view::workspace::problem::Problem;
use vessel_proto::ProjectId;
use vessel_proto::registry::{
    CreateProjectDirectory, DirectoryName, OPEN_PROJECT_WORKSPACE_PROTOCOL,
};
use vessel_proto::workspace::{AddProject, CloneProject, ProjectInfo, ProjectState};

use super::{After, PendingProject};
use crate::shell::Shell;

/// Paseo's name check before asking: empty, `.`, `..` or a separator.
fn name_is_usable(name: &str) -> bool {
    let trimmed = name.trim();
    !(trimmed.is_empty() || trimmed == "." || trimmed == ".." || trimmed.contains(['/', '\\']))
}

impl Shell {
    pub(super) fn add_flow_begin(
        &mut self,
        page: PageId,
        cx: &mut Context<'_, Self>,
    ) -> Option<ProjectFlowTicket> {
        let host = self.add_flow_host()?;
        let sheet = &mut self.areas.workspace.add_flow;
        let open = sheet.open.as_mut()?;
        if open.flow.page().kind.id() != page || open.flow.page().submitting {
            return None;
        }
        sheet.requests = sheet.requests.next();
        let _prior = sheet
            .pending
            .insert(sheet.requests, PendingProject { host, clone: None });
        open.submission = Some(sheet.requests);
        open.debounce = None;
        open.flow.begin(page);
        sheet.field.set_editability(Editability::ReadOnly, cx);
        sheet.location.set_editability(Editability::ReadOnly, cx);
        Some(sheet.requests)
    }

    /// Reuse the same captured host for the registration field and the ticketed Link exchange.
    pub(super) fn add_flow_register_directory(
        &mut self,
        page: PageId,
        path: std::path::PathBuf,
        cx: &mut Context<'_, Self>,
    ) {
        let Some(host) = self.add_flow_host() else {
            return;
        };
        if !self
            .areas
            .workspace
            .add_flow
            .open
            .as_ref()
            .is_some_and(|open| open.host.as_ref() == Some(&host))
        {
            return;
        }
        let Some(ticket) = self.add_flow_begin(page, cx) else {
            return;
        };
        let machine = host.machine().as_str().to_owned();
        let exact_node = self
            .directory_offers(&host, OPEN_PROJECT_WORKSPACE_PROTOCOL)
            .then_some(host.node());
        self.ask(
            &machine,
            Ask::ProjectFlow {
                host,
                ask: ProjectAsk::Add(
                    AddProject {
                        path,
                        name: None,
                        exact_node,
                    },
                    ticket,
                ),
            },
        );
    }

    pub(super) fn add_flow_clone(&mut self, parent: String, cx: &mut Context<'_, Self>) {
        let Some(open) = &self.areas.workspace.add_flow.open else {
            return;
        };
        let PageKind::GithubLocation { repository, .. } = &open.flow.page().kind else {
            return;
        };
        let repository = repository.clone();
        self.add_flow_clone_repository(&repository, parent, PageId::GithubLocation, cx);
    }

    pub(super) fn add_flow_clone_repository(
        &mut self,
        repository: &Repository,
        parent: String,
        page: PageId,
        cx: &mut Context<'_, Self>,
    ) {
        let words = self.t.lang.add_flow();
        let url = match clone_remote(repository).parse() {
            Ok(url) => url,
            Err(refused) => {
                let said = format!("{refused}");
                if let Some(open) = &mut self.areas.workspace.add_flow.open {
                    open.flow.fail(
                        page,
                        if said.is_empty() {
                            words.cannot_clone.to_owned()
                        } else {
                            said
                        },
                    );
                }
                cx.notify();
                return;
            }
        };
        let Some(host) = self.add_flow_host() else {
            return;
        };
        let Some(ticket) = self.add_flow_begin(page, cx) else {
            return;
        };
        let _was = self
            .areas
            .workspace
            .add_flow
            .last_clone_parent
            .insert(host.node(), parent.clone());
        self.add_flow_ask(ProjectAsk::Clone(
            CloneProject {
                url,
                parent: parent.into(),
                folder: None,
                name: None,
            },
            ticket,
        ));
        cx.notify();
    }

    /// Enter on the name page: Paseo's check, then the node makes it.
    pub(super) fn add_flow_create(&mut self, cx: &mut Context<'_, Self>) {
        let words = self.t.lang.add_flow();
        let sheet = &mut self.areas.workspace.add_flow;
        let Some(open) = &mut sheet.open else {
            return;
        };
        let page = open.flow.page();
        let PageKind::NewDirectoryName { machine, parent } = &page.kind else {
            return;
        };
        if page.submitting || (open.tabbed && parent.trim().is_empty()) {
            return;
        }
        let (machine, parent) = (machine.clone(), parent.clone());
        let name = page.field.trim().to_owned();
        let parsed = name_is_usable(&name)
            .then(|| DirectoryName::parse(&name).ok())
            .flatten();
        let Some(name) = parsed else {
            open.flow
                .fail(PageId::NewDirectoryName, words.enter_name.to_owned());
            cx.notify();
            return;
        };
        let Some(context) = self
            .fleet
            .machines
            .iter()
            .find(|known| known.name == machine)
            .and_then(vessel_app_view::Machine::connection_context)
        else {
            open.flow
                .fail(PageId::NewDirectoryName, words.cannot_create.to_owned());
            cx.notify();
            return;
        };
        let Ok(ticket) = sheet.directory_tickets.issue() else {
            open.flow
                .fail(PageId::NewDirectoryName, words.cannot_create.to_owned());
            cx.notify();
            return;
        };
        open.directory = Some(ticket);
        open.flow.begin(PageId::NewDirectoryName);
        sheet.field.set_editability(Editability::ReadOnly, cx);
        sheet.location.set_editability(Editability::ReadOnly, cx);
        self.ask(
            &machine,
            Ask::Project(ProjectAsk::CreateDirectory {
                context,
                ticket,
                ask: CreateProjectDirectory {
                    parent: parent.into(),
                    name,
                },
            }),
        );
        cx.notify();
    }

    pub(in crate::areas::workspace) fn project_directory_created(
        &mut self,
        context: &ConnectionContext,
        ticket: FileTicket,
        result: Result<ProjectInfo, Problem>,
        cx: &mut Context<'_, Self>,
    ) {
        let Some(open) = &mut self.areas.workspace.add_flow.open else {
            return;
        };
        let machine = context.machine().as_str();
        if open.directory != Some(ticket)
            || !open.flow.page().submitting
            || !matches!(&open.flow.page().kind, PageKind::NewDirectoryName { machine: current, .. } if current == machine)
        {
            return;
        }
        open.directory = None;
        self.areas
            .workspace
            .add_flow
            .field
            .set_editability(Editability::Editable, cx);
        self.areas
            .workspace
            .add_flow
            .location
            .set_editability(Editability::Editable, cx);
        // The link fences the actual call. This second check covers a result
        // already queued when the original admission was retired.
        let live = self.fleet.machines.iter().any(|known| {
            known.name == machine && known.connection_context().as_ref() == Some(context)
        });
        self.took_project(
            machine,
            None,
            Form::Directory,
            if live { result } else { Err(Problem::Unsent) },
            cx,
        );
    }

    /// A watcher can settle the same admitted clone after its first reply.
    pub(in crate::areas::workspace) fn add_flow_clone_settled(
        &mut self,
        machine: &str,
        project: ProjectId,
        result: Result<ProjectInfo, Problem>,
        cx: &mut Context<'_, Self>,
    ) {
        let ticket = self
            .areas
            .workspace
            .add_flow
            .pending
            .iter()
            .find_map(|(ticket, pending)| {
                (pending.clone == Some(project) && pending.host.machine().as_str() == machine)
                    .then_some(*ticket)
            });
        if ticket.is_some() {
            self.took_project(machine, ticket, Form::Clone, result, cx);
        }
    }

    fn add_flow_accept_submission(
        &mut self,
        machine: &str,
        ticket: ProjectFlowTicket,
        result: &Result<ProjectInfo, Problem>,
    ) -> bool {
        let host = self.add_flow_connection(machine);
        let pending = &mut self.areas.workspace.add_flow.pending;
        let Some(asked) = pending
            .get_mut(&ticket)
            .filter(|asked| asked.host.machine().as_str() == machine)
        else {
            return false;
        };
        let still_current = Some(&asked.host) == host.as_ref();
        if still_current
            && let Ok(project) = result
            && matches!(project.state, ProjectState::Cloning { .. })
        {
            asked.clone = Some(project.id);
        } else {
            let _settled = pending.remove(&ticket);
        }
        still_current
    }

    /// The node answered the sheet's add, clone or new directory.
    pub(in crate::areas::workspace) fn took_project(
        &mut self,
        machine: &str,
        ticket: Option<ProjectFlowTicket>,
        form: Form,
        result: Result<ProjectInfo, Problem>,
        cx: &mut Context<'_, Self>,
    ) {
        if let Some(ticket) = ticket
            && !self.add_flow_accept_submission(machine, ticket, &result)
        {
            return;
        }
        let words = self.t.lang.add_flow();
        let page_words = self.words();
        if let Ok(project) = &result
            && let Some(view) = self.areas.workspace.projects.get_mut(machine)
        {
            view.took(project.clone());
        }
        let host = self.add_flow_host();
        let sheet = &mut self.areas.workspace.add_flow;
        let Some(open) = &mut sheet.open else {
            return;
        };
        let page = match form {
            // Browse adds from the method page (Paseo's `"method"` source).
            Form::Folder if open.flow.page().kind.id() == PageId::Method => PageId::Method,
            Form::Folder => PageId::DirectorySearch,
            Form::Clone if open.flow.page().kind.id() == PageId::GithubSearch => {
                PageId::GithubSearch
            }
            Form::Clone => PageId::GithubLocation,
            Form::Directory => PageId::NewDirectoryName,
            Form::New => return,
        };
        if ticket.is_some() {
            if open.submission != ticket
                || open.host != host
                || open.flow.page().kind.machine() != Some(machine)
                || open.flow.page().kind.id() != page
            {
                return;
            }
            if result
                .as_ref()
                .is_ok_and(|project| matches!(project.state, ProjectState::Cloning { .. }))
            {
                return;
            }
            open.submission = None;
            sheet.field.set_editability(Editability::Editable, cx);
            sheet.location.set_editability(Editability::Editable, cx);
        }
        match result {
            Ok(ProjectInfo {
                state: ProjectState::CloneFailed { message, .. },
                ..
            }) => {
                let error = if message.is_empty() {
                    words.cannot_clone.to_owned()
                } else {
                    message
                };
                open.flow.fail(page, error);
            }
            Ok(project) => {
                sheet.open = None;
                sheet.after = Some(if project.state == ProjectState::Ready {
                    After::Chat {
                        machine: machine.to_owned(),
                        project: project.id,
                    }
                } else {
                    After::Projects(machine.to_owned())
                });
            }
            Err(problem) => {
                let said = page_words.problem(&problem);
                let message = match form {
                    Form::Folder if said.contains("does not exist") => words.not_found.to_owned(),
                    Form::Folder | Form::New => words.cannot_add.to_owned(),
                    Form::Clone if said.is_empty() => words.cannot_clone.to_owned(),
                    Form::Directory if said.is_empty() => words.cannot_create.to_owned(),
                    Form::Clone | Form::Directory => said,
                };
                open.flow.fail(page, message);
            }
        }
    }

    /// The move a success asked for, now that there is a window; the keys
    /// go back where they were before the sheet first.
    pub(super) fn add_flow_after(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        let sheet = &mut self.areas.workspace.add_flow;
        let Some(after) = sheet.after.take() else {
            return;
        };
        sheet.field.clear(window, cx);
        let owner = sheet.field.focus_handle(cx);
        sheet.prior.restore_if_owned(&owner, window, cx);
        match after {
            After::Chat { machine, project } => self.chat_in_project(machine, project, window, cx),
            After::Projects(machine) => {
                self.areas.settings.machine = Some(machine);
                self.open_settings(
                    Some(vessel_app_view::settings::Section::Projects),
                    window,
                    cx,
                );
            }
        }
        cx.notify();
    }
}
