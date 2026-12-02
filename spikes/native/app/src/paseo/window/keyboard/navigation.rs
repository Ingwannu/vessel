//! Read the selected host's mounted project directory and run its usual
//! selection operations. Palette rows carry identities, not stale positions.

use gpui::{App, Context, EntityId, Window};
use vessel_app_link::paseo::projects::{Project, ProjectId, Workspace, WorkspaceId};
use vessel_app_view::{
    layout::{Direction, LayoutAction, TabIndex},
    shortcuts::{Action, engine::ShortcutIndex},
};

use super::{Desktop, Overlay, Route};
use crate::paseo::{
    projects::{WorkspaceTabAction, select_opened, select_project, workspace_tab_action},
    terminal,
};

#[derive(Clone, PartialEq, Eq)]
pub(super) enum Target {
    Page(Route),
    Shortcuts,
    Project(EntityId, ProjectId),
    Workspace(EntityId, WorkspaceId),
}

pub(super) struct Row {
    pub(super) title: String,
    pub(super) detail: Option<String>,
    pub(super) target: Target,
}

impl Desktop {
    fn project_catalog<'a>(&self, cx: &'a App) -> (&'a [Project], &'a [Workspace]) {
        let Some(pages) = self.scope.as_ref().and_then(|scope| scope.pages.as_ref()) else {
            return (&[], &[]);
        };
        pages.projects().read(cx).catalog(cx)
    }

    pub(super) fn palette_rows(&self, cx: &App) -> Vec<Row> {
        let (projects, workspaces) = self.project_catalog(cx);
        let scope = self.selection().map(|selection| selection.entity_id());
        let workspace_rows = scope.into_iter().flat_map(|owner| {
            workspaces.iter().map(move |workspace| Row {
                title: workspace.name.clone(),
                detail: Some(workspace.project.name.clone()),
                target: Target::Workspace(owner, workspace.id.clone()),
            })
        });
        let project_rows = scope.into_iter().flat_map(|owner| {
            projects.iter().map(move |project| Row {
                title: project.name.clone(),
                detail: Some("Project".to_owned()),
                target: Target::Project(owner, project.id.clone()),
            })
        });
        let settings = Row {
            title: "Keyboard Shortcuts".to_owned(),
            detail: None,
            target: Target::Shortcuts,
        };
        let commands = Route::ALL.into_iter().map(|route| Row {
            title: route.label().to_owned(),
            detail: None,
            target: Target::Page(route),
        });
        let query = self.keyboard.query.trim().to_lowercase();
        workspace_rows
            .chain(project_rows)
            .chain(commands)
            .chain(std::iter::once(settings))
            .filter(|row| {
                query.split_whitespace().all(|word| {
                    row.title.to_lowercase().contains(word)
                        || row
                            .detail
                            .as_deref()
                            .is_some_and(|detail| detail.to_lowercase().contains(word))
                })
            })
            .collect()
    }

    pub(super) fn choose_command(
        &mut self,
        target: &Target,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        match target {
            Target::Page(route) => {
                self.close_keyboard(window, cx);
                self.show(*route, cx);
            }
            Target::Shortcuts => self.open_keyboard(Overlay::Edit, window, cx),
            Target::Project(owner, id) => {
                let (projects, _) = self.project_catalog(cx);
                if !projects.iter().any(|project| &project.id == id) {
                    return;
                }
                let Some(selection) = self
                    .selection()
                    .filter(|selection| selection.entity_id() == *owner)
                else {
                    return;
                };
                self.close_keyboard(window, cx);
                select_project(&selection, id, cx);
                self.show(Route::Projects, cx);
            }
            Target::Workspace(owner, id) => {
                if self
                    .selection()
                    .is_some_and(|selection| selection.entity_id() == *owner)
                    && let Some(workspace) = self.workspace(id, cx)
                {
                    self.close_keyboard(window, cx);
                    self.open_keyboard_workspace(&workspace, cx);
                }
            }
        }
    }

    fn workspace(&self, id: &WorkspaceId, cx: &App) -> Option<Workspace> {
        self.project_catalog(cx)
            .1
            .iter()
            .find(|workspace| &workspace.id == id)
            .cloned()
    }

    fn selection(&self) -> Option<gpui::Entity<crate::paseo::Selection>> {
        self.scope
            .as_ref()
            .map(|scope| scope.page.selection.clone())
    }

    fn open_keyboard_workspace(&mut self, workspace: &Workspace, cx: &mut Context<'_, Self>) {
        if let Some(selection) = self.selection() {
            select_opened(&selection, workspace, cx);
            self.show(Route::Agents, cx);
        }
    }

    pub(super) fn move_tab(
        &self,
        action: Action,
        index: Option<ShortcutIndex>,
        cx: &mut App,
    ) -> bool {
        let (layout, workspace) = match action {
            Action::PreviousTab => (
                LayoutAction::StepTab(Direction::Left),
                WorkspaceTabAction::Previous,
            ),
            Action::NextTab => (
                LayoutAction::StepTab(Direction::Right),
                WorkspaceTabAction::Next,
            ),
            Action::JumpTab => {
                let Some(index) = index else { return false };
                let offset = usize::from(index.get().saturating_sub(1));
                (
                    LayoutAction::JumpTab(TabIndex::new(offset)),
                    WorkspaceTabAction::Jump(offset),
                )
            }
            Action::Palette
            | Action::SearchFiles
            | Action::Help
            | Action::Settings
            | Action::CycleTheme
            | Action::NewWindow
            | Action::CloseWindow
            | Action::Fullscreen
            | Action::ZoomIn
            | Action::ZoomOut
            | Action::ActualSize
            | Action::OpenProject
            | Action::NewSession
            | Action::JumpSession
            | Action::PreviousSession
            | Action::NextSession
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
            | Action::EditQueued => return false,
        };
        if self.route == Route::Terminal
            && self
                .page()
                .is_some_and(|view| terminal::terminal_tab_action(&view, layout, cx))
        {
            return true;
        }
        self.workspace_tabs()
            .is_some_and(|tabs| workspace_tab_action(tabs, workspace, cx))
    }

    pub(super) fn move_workspace(
        &mut self,
        action: Action,
        index: Option<ShortcutIndex>,
        cx: &mut Context<'_, Self>,
    ) -> bool {
        let Some(selection) = self.selection() else {
            return false;
        };
        let current = selection.read(cx).workspace_id.as_deref();
        let (_, workspaces) = self.project_catalog(cx);
        let cursor = workspaces
            .iter()
            .position(|workspace| Some(workspace.id.as_str()) == current);
        let offset = match action {
            Action::JumpSession => index.map(|index| usize::from(index.get().saturating_sub(1))),
            Action::PreviousSession => Some(match cursor {
                None | Some(0) => workspaces.len().saturating_sub(1),
                Some(cursor) => cursor.saturating_sub(1),
            }),
            Action::NextSession => Some(cursor.map_or(0, |cursor| {
                let next = cursor.saturating_add(1);
                if next < workspaces.len() { next } else { 0 }
            })),
            Action::Palette
            | Action::SearchFiles
            | Action::Help
            | Action::Settings
            | Action::CycleTheme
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
            | Action::EditQueued => None,
        };
        let Some(target) = offset.and_then(|offset| workspaces.get(offset)).cloned() else {
            return false;
        };
        self.open_keyboard_workspace(&target, cx);
        true
    }
}
