//! The mounted workspace strip is scoped to an authenticated host. Selection
//! changes open tabs, and every switch uses a descriptor from the daemon.

mod draw;
mod hydrate;
mod lifecycle;
mod persistence;

pub(in crate::paseo) use persistence::{
    flush_workspace_persistence, install_workspace_persistence,
};

use gpui::{AnyView, App, AppContext as _, Context, Subscription, Task};
use vessel_app_link::paseo::{
    projects::{
        HostId, ProjectDirectory, ProjectId, Workspace, WorkspaceId,
        tabs_store::{HostTabs, MAX_TABS, TabBookmark},
    },
    transport::{PaseoConnection, PaseoGeneration},
};

use self::lifecycle::Lifecycle;
use super::connection;
use crate::paseo::{PageContext, Selection};

/// Relative or zero-based navigation on the real mounted workspace tabs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::paseo) enum WorkspaceTabAction {
    Previous,
    Next,
    Jump(usize),
}

pub(in crate::paseo) fn mount_workspace_tabs(page: &PageContext, cx: &mut App) -> AnyView {
    cx.new(|cx| WorkspaceTabs::new(page.clone(), cx)).into()
}

pub(in crate::paseo) fn workspace_tab_action(
    view: &AnyView,
    action: WorkspaceTabAction,
    cx: &mut App,
) -> bool {
    view.clone()
        .downcast::<WorkspaceTabs>()
        .is_ok_and(|tabs| tabs.update(cx, |tabs, cx| tabs.navigate(action, cx)))
}

struct WorkspaceTabs {
    page: PageContext,
    host: Option<HostId>,
    generation: Option<PaseoGeneration>,
    model: HostTabs,
    resolved: Vec<Workspace>,
    hydration: Option<Task<()>>,
    restore_on_start: bool,
    lifecycle: Lifecycle,
    error: Option<String>,
    _connection: Task<()>,
    _selection: Subscription,
}

impl WorkspaceTabs {
    fn new(page: PageContext, cx: &mut Context<'_, Self>) -> Self {
        let connection_task = connection::follow(&page.client, Self::connection_changed, cx);
        let selection_subscription =
            cx.observe(&page.selection, |this, _, cx| this.selection_changed(cx));
        Self {
            page,
            host: None,
            generation: None,
            model: HostTabs::default(),
            resolved: Vec::new(),
            hydration: None,
            restore_on_start: true,
            lifecycle: Lifecycle::default(),
            error: None,
            _connection: connection_task,
            _selection: selection_subscription,
        }
    }

    fn connection_changed(&mut self, state: &PaseoConnection, cx: &mut Context<'_, Self>) {
        let generation = connection::generation(state);
        if self.generation == generation {
            return;
        }
        self.generation = generation;
        self.hydration = None;
        self.resolved.clear();
        self.lifecycle.disconnected();
        if let PaseoConnection::Connected { server, .. } = state
            && let Ok(host) = HostId::try_from(server.server_id.clone())
        {
            if self.host.as_ref() != Some(&host) {
                self.model = persistence::host(&host, cx);
                self.host = Some(host);
            }
            if self.page.selection.read(cx).project_id.is_some() {
                self.restore_on_start = false;
                // A new connection always reloads the entire strip below.
                let _needs_resolution = self.observe_selection(cx);
            }
            self.reload(cx);
        }
        cx.notify();
    }

    fn directory(&self) -> Option<(ProjectDirectory, PaseoGeneration)> {
        let generation = self.generation?;
        connection::is_current(&self.page.client, generation).then(|| {
            (
                ProjectDirectory::new(self.page.client.clone(), generation),
                generation,
            )
        })
    }

    fn selection_changed(&mut self, cx: &mut Context<'_, Self>) {
        self.restore_on_start = false;
        self.lifecycle.clear_confirmation();
        if self.host.is_some() && self.observe_selection(cx) {
            self.reload(cx);
        }
        cx.notify();
    }

    fn observe_selection(&mut self, cx: &mut Context<'_, Self>) -> bool {
        let selected = self.page.selection.read(cx);
        let Some(tab) = bookmark(selected) else {
            if self.model.active.take().is_some() {
                self.save(cx);
            }
            return false;
        };
        let needs_resolution = !self.resolved.iter().any(|row| row.id == tab.workspace);
        self.model.active = Some(tab.workspace.clone());
        if let Some(current) = self
            .model
            .open
            .iter_mut()
            .find(|row| row.workspace == tab.workspace)
        {
            *current = tab;
        } else {
            // Keep a bounded strip. A closed tab is still available in Projects.
            if self.model.open.len() == MAX_TABS {
                let _oldest = self.model.open.remove(0);
            }
            self.model.open.push(tab);
        }
        self.save(cx);
        needs_resolution
    }

    fn save(&self, cx: &mut App) {
        if let Some(host) = &self.host {
            persistence::remember(host, &self.model, cx);
        }
    }

    fn current_workspace(&self, cx: &App) -> Option<&Workspace> {
        let selected = self.page.selection.read(cx).workspace_id.as_deref()?;
        self.resolved.iter().find(|row| row.id.as_str() == selected)
    }

    fn open(&self, id: &WorkspaceId, cx: &mut Context<'_, Self>) -> bool {
        let Some(workspace) = self.resolved.iter().find(|row| &row.id == id) else {
            return false;
        };
        if self.directory().is_none()
            || self.page.selection.read(cx).workspace_id.as_deref() == Some(id.as_str())
        {
            return false;
        }
        super::select_opened(&self.page.selection, workspace, cx);
        true
    }

    fn navigate(&self, action: WorkspaceTabAction, cx: &mut Context<'_, Self>) -> bool {
        let open = self
            .model
            .open
            .iter()
            .filter(|tab| self.resolved.iter().any(|row| row.id == tab.workspace))
            .collect::<Vec<_>>();
        let selected = self.page.selection.read(cx).workspace_id.as_deref();
        let active = open
            .iter()
            .position(|tab| Some(tab.workspace.as_str()) == selected);
        let idx = match (action, active) {
            (WorkspaceTabAction::Jump(index), _) => index,
            (WorkspaceTabAction::Next, Some(index)) if index.saturating_add(1) < open.len() => {
                index.saturating_add(1)
            }
            (WorkspaceTabAction::Next, _) => 0,
            (WorkspaceTabAction::Previous, Some(index)) if index > 0 => index.saturating_sub(1),
            (WorkspaceTabAction::Previous, _) => open.len().saturating_sub(1),
        };
        open.get(idx)
            .is_some_and(|tab| self.open(&tab.workspace, cx))
    }

    fn close(&mut self, id: &WorkspaceId, cx: &mut Context<'_, Self>) {
        self.remove_open_tab(id, cx);
        self.save(cx);
        cx.notify();
    }

    fn remove_open_tab(&mut self, id: &WorkspaceId, cx: &mut Context<'_, Self>) {
        let Some(index) = self.model.open.iter().position(|tab| &tab.workspace == id) else {
            return;
        };
        let _closed = self.model.open.remove(index);
        self.resolved.retain(|row| &row.id != id);
        let selected = self.page.selection.read(cx).workspace_id.as_deref() == Some(id.as_str());
        if selected {
            let neighbor = self
                .model
                .open
                .get(index)
                .or_else(|| self.model.open.last());
            if !neighbor.is_some_and(|next| self.open(&next.workspace, cx)) {
                super::selection::clear_workspace(&self.page.selection, cx);
            }
        }
        if self.model.active.as_ref() == Some(id) || selected {
            self.model.active = bookmark(self.page.selection.read(cx)).map(|tab| tab.workspace);
        }
    }
}

fn bookmark(selected: &Selection) -> Option<TabBookmark> {
    Some(TabBookmark {
        project: ProjectId::try_from(selected.project_id.clone()?).ok()?,
        workspace: WorkspaceId::try_from(selected.workspace_id.clone()?).ok()?,
        agent: selected.agent_id.clone(),
    })
}
