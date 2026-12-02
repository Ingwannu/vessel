//! Native navigation over the selected Paseo daemon's project registry.
//! The shared shell selection is the only workspace navigation state.

mod connection;
mod draw;
mod hosts;
mod launch;
mod selection;
mod tabs;

pub(super) use hosts::mount_hosts;
pub(super) use selection::{select_opened, select_project};
pub(super) use tabs::{
    WorkspaceTabAction, flush_workspace_persistence, install_workspace_persistence,
    mount_workspace_tabs, workspace_tab_action,
};

use std::collections::{HashMap, HashSet};
use std::future::Future;

use gpui::{App, AppContext as _, Context, Entity, Subscription, Task, Window};
use vessel_app_kit::TextField;
use vessel_app_link::paseo::{
    projects::{
        DirectoryError, DirectoryPath, Project, ProjectDirectory, ProjectId, Workspace,
        WorkspaceCursor, WorkspacePage, creation::LaunchWorkspace,
    },
    transport::{PaseoConnection, PaseoGeneration},
};

use super::{PageContext, Selection};

pub(super) fn mount(page: &PageContext, window: &mut Window, cx: &mut App) -> Entity<ProjectsPage> {
    cx.new(|cx| ProjectsPage::new(page.clone(), window, cx))
}

pub(super) struct ProjectsPage {
    page: PageContext,
    query: TextField,
    folders: Option<Vec<DirectoryPath>>,
    projects: Option<Vec<Project>>,
    workspace_project: Option<ProjectId>,
    workspaces: Vec<Workspace>,
    next: Option<WorkspaceCursor>,
    launches: HashMap<LaunchWorkspace, Entity<launch::AgentLaunchForm>>,
    observed_selection: Selection,
    refresh_after_selection: bool,
    generation: Option<PaseoGeneration>,
    pending: Option<Task<()>>,
    error: Option<String>,
    _connection: Task<()>,
    _selection: Subscription,
}

#[derive(Clone, Copy)]
enum FolderAction {
    AddProject,
    OpenWorkspace,
}

enum Reply {
    Projects(Vec<Project>),
    Workspaces { page: WorkspacePage, append: bool },
    Folders(Vec<DirectoryPath>),
    ProjectAdded(Project),
    WorkspaceOpened(Workspace),
}

impl ProjectsPage {
    fn new(page: PageContext, window: &mut Window, cx: &mut Context<'_, Self>) -> Self {
        let query = TextField::with_change(
            "Folder path or search",
            Self::search_submitted,
            |_, _, cx| cx.notify(),
            window,
            cx,
        );
        query.set_accessible_label("Folder path or search", cx);
        let connection_task = connection::follow(&page.client, Self::connection_changed, cx);
        let selection_subscription =
            cx.observe(&page.selection, |this, _, cx| this.selection_changed(cx));
        Self {
            page,
            query,
            folders: None,
            projects: None,
            workspace_project: None,
            workspaces: Vec::new(),
            next: None,
            launches: HashMap::new(),
            observed_selection: Selection::default(),
            refresh_after_selection: false,
            generation: None,
            pending: None,
            error: None,
            _connection: connection_task,
            _selection: selection_subscription,
        }
    }

    fn begin_launch(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        let Some(target) = launch::target(self.page.selection.read(cx)) else {
            return;
        };
        if !self.ready() {
            return;
        }
        let page = self.page.clone();
        let _launch = self
            .launches
            .entry(target.clone())
            .or_insert_with(|| cx.new(|cx| launch::AgentLaunchForm::new(page, target, window, cx)));
        cx.notify();
    }

    /// The palette reads the same authenticated directory as the navigation
    /// page. A stale host or replaced project has no selectable rows.
    pub(super) fn catalog(&self, cx: &App) -> (&[Project], &[Workspace]) {
        if !self
            .generation
            .is_some_and(|generation| connection::is_current(&self.page.client, generation))
        {
            return (&[], &[]);
        }
        let selected = self.page.selection.read(cx).project_id.as_deref();
        let workspace_project = self.workspace_project.as_ref().map(ProjectId::as_str);
        let workspaces: &[Workspace] = if selected.is_some() && workspace_project == selected {
            &self.workspaces
        } else {
            &[]
        };
        (self.projects.as_deref().unwrap_or_default(), workspaces)
    }

    fn connection_changed(&mut self, state: &PaseoConnection, cx: &mut Context<'_, Self>) {
        let generation = connection::generation(state);
        if self.generation != generation {
            self.generation = generation;
            self.pending = None;
            self.error = None;
            self.folders = None;
            self.projects = None;
            self.reset_workspaces();
            if generation.is_some() {
                self.refresh(cx);
            }
        }
        cx.notify();
    }

    fn reset_workspaces(&mut self) {
        self.workspace_project = None;
        self.workspaces.clear();
        self.next = None;
    }

    fn directory(&self) -> Option<ProjectDirectory> {
        self.generation
            .map(|generation| ProjectDirectory::new(self.page.client.clone(), generation))
    }

    fn refresh(&mut self, cx: &mut Context<'_, Self>) {
        let Some(directory) = self.directory() else {
            return;
        };
        self.run(
            async move { Ok(Reply::Projects(directory.projects().await?)) },
            cx,
        );
    }

    fn selection_changed(&mut self, cx: &mut Context<'_, Self>) {
        let selection = self.page.selection.read(cx);
        // The agent tab can change without changing the directory routing.
        if self.observed_selection.project_id != selection.project_id
            || self.observed_selection.workspace_id != selection.workspace_id
        {
            self.observed_selection.clone_from(selection);
            self.refresh_after_selection =
                self.refresh_after_selection || self.selection_missing_from_lists(cx);
        }
        self.sync_project(cx);
    }

    fn sync_project(&mut self, cx: &mut Context<'_, Self>) {
        let selected = self.page.selection.read(cx).project_id.as_deref();
        if self
            .workspace_project
            .as_ref()
            .is_some_and(|id| Some(id.as_str()) != selected)
        {
            self.reset_workspaces();
        }
        if self.ready() {
            if std::mem::take(&mut self.refresh_after_selection)
                && self.selection_missing_from_lists(cx)
            {
                self.refresh(cx);
            } else if self.workspace_project.is_none()
                && let Some(project) = self.selected_project(cx)
            {
                self.fetch_workspaces(project.id.clone(), None, cx);
            }
        }
        cx.notify();
    }

    fn selection_missing_from_lists(&self, cx: &App) -> bool {
        let selection = self.page.selection.read(cx);
        (selection.project_id.is_some() && self.selected_project(cx).is_none())
            || selection
                .workspace_id
                .as_deref()
                .is_some_and(|id| !self.workspaces.iter().any(|row| row.id.as_str() == id))
    }

    fn selected_project(&self, cx: &App) -> Option<&Project> {
        let selected = self.page.selection.read(cx).project_id.as_deref()?;
        self.projects
            .as_deref()?
            .iter()
            .find(|project| project.id.as_str() == selected)
    }

    fn select_project(&mut self, id: &ProjectId, cx: &mut Context<'_, Self>) {
        if !self.ready() {
            return;
        }
        select_project(&self.page.selection, id, cx);
        self.sync_project(cx);
    }

    fn fetch_workspaces(
        &mut self,
        project: ProjectId,
        cursor: Option<WorkspaceCursor>,
        cx: &mut Context<'_, Self>,
    ) {
        let Some(directory) = self.directory() else {
            return;
        };
        self.workspace_project = Some(project.clone());
        self.run(
            async move {
                let page = directory.workspaces(&project, cursor.as_ref()).await?;
                Ok(Reply::Workspaces {
                    page,
                    append: cursor.is_some(),
                })
            },
            cx,
        );
    }

    fn load_more(&mut self, cx: &mut Context<'_, Self>) {
        if self.ready()
            && let (Some(project), Some(cursor)) = (self.selected_project(cx), &self.next)
        {
            self.fetch_workspaces(project.id.clone(), Some(cursor.clone()), cx);
        }
    }

    fn open_registered(&self, workspace: &Workspace, cx: &mut Context<'_, Self>) {
        if self.ready()
            && self
                .selected_project(cx)
                .is_some_and(|project| project.id == workspace.project.id)
        {
            select_opened(&self.page.selection, workspace, cx);
        }
    }

    fn search_submitted(
        &mut self,
        query: String,
        _window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        self.search(query, cx);
    }

    fn search(&mut self, query: String, cx: &mut Context<'_, Self>) {
        let Some(directory) = self.directory() else {
            return;
        };
        if self.ready() {
            self.folders = None;
            self.run(
                async move {
                    let query = query.trim();
                    let query = if query.is_empty() { "~/" } else { query };
                    Ok(Reply::Folders(directory.folders(query).await?))
                },
                cx,
            );
        }
    }

    fn act_on_folder(
        &mut self,
        action: FolderAction,
        path: DirectoryPath,
        cx: &mut Context<'_, Self>,
    ) {
        let Some(directory) = self.directory() else {
            return;
        };
        self.run(
            async move {
                Ok(match action {
                    FolderAction::AddProject => {
                        Reply::ProjectAdded(directory.add_project(&path).await?)
                    }
                    FolderAction::OpenWorkspace => {
                        Reply::WorkspaceOpened(directory.open_directory(&path).await?)
                    }
                })
            },
            cx,
        );
    }

    fn act_on_field(&mut self, action: FolderAction, cx: &mut Context<'_, Self>) {
        if let Ok(path) = DirectoryPath::try_from(self.query.text(cx).trim().to_owned()) {
            self.act_on_folder(action, path, cx);
        }
    }

    fn ready(&self) -> bool {
        self.pending.is_none()
            && self
                .generation
                .is_some_and(|generation| connection::is_current(&self.page.client, generation))
    }

    fn run(
        &mut self,
        operation: impl Future<Output = Result<Reply, DirectoryError>> + Send + 'static,
        cx: &mut Context<'_, Self>,
    ) {
        if !self.ready() {
            return;
        }
        self.error = None;
        let Some(generation) = self.generation else {
            return;
        };
        let request = self.page.runtime.spawn(operation);
        self.pending = Some(cx.spawn(async move |this, cx| {
            let result = match request.await {
                Ok(result) => result.map_err(|error| error.to_string()),
                Err(_) => Err("Directory request stopped".to_owned()),
            };
            let _updated = this.update(cx, |this, cx| {
                if connection::is_current(&this.page.client, generation) {
                    this.completed(result, cx);
                }
            });
        }));
        cx.notify();
    }

    fn completed(&mut self, result: Result<Reply, String>, cx: &mut Context<'_, Self>) {
        self.pending = None;
        match result {
            Ok(Reply::Projects(projects)) => self.refreshed(projects, cx),
            Ok(Reply::Workspaces { page, append }) => self.workspace_page(page, append, cx),
            Ok(Reply::Folders(folders)) => self.folders = Some(folders),
            Ok(Reply::ProjectAdded(project)) => {
                select_project(&self.page.selection, &project.id, cx);
                self.refresh(cx);
            }
            Ok(Reply::WorkspaceOpened(workspace)) => {
                select_opened(&self.page.selection, &workspace, cx);
                self.refresh(cx);
            }
            Err(error) => self.error = Some(error),
        }
        self.sync_project(cx);
    }

    fn refreshed(&mut self, projects: Vec<Project>, cx: &mut Context<'_, Self>) {
        self.projects = Some(projects);
        #[cfg(target_os = "macos")]
        crate::paseo::macos_frame::project_list_applied();
        self.reset_workspaces();
        if let Some(project) = self.selected_project(cx) {
            let project = project.id.clone();
            self.refresh_after_selection = false;
            self.fetch_workspaces(project, None, cx);
        } else if !self.refresh_after_selection {
            selection::clear_project(&self.page.selection, cx);
        }
    }

    fn workspace_page(&mut self, page: WorkspacePage, append: bool, cx: &mut Context<'_, Self>) {
        let selected = self.page.selection.read(cx).project_id.as_deref();
        if self.workspace_project.as_ref().map(ProjectId::as_str) != selected {
            self.sync_project(cx);
            return;
        }
        if !append {
            self.workspaces.clear();
        }
        let mut seen = self
            .workspaces
            .iter()
            .map(|row| row.id.clone())
            .collect::<HashSet<_>>();
        self.workspaces.extend(
            page.entries
                .into_iter()
                .filter(|row| seen.insert(row.id.clone())),
        );
        self.next = page.next;
        self.reconcile_open_workspace(cx);
    }

    fn reconcile_open_workspace(&self, cx: &mut Context<'_, Self>) {
        let Some(id) = self.page.selection.read(cx).workspace_id.as_deref() else {
            return;
        };
        if let Some(row) = self.workspaces.iter().find(|row| row.id.as_str() == id) {
            select_opened(&self.page.selection, row, cx);
        } else if self.next.is_none() && !self.refresh_after_selection {
            // A first page says nothing about the previously opened workspace
            // beyond that page. A concurrent path open may need a newer snapshot.
            selection::clear_workspace(&self.page.selection, cx);
        }
    }
}
