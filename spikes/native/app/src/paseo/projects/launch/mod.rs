//! Retained GPUI launch form for exactly one workspace on the selected host.
//! The editors and immutable request live in the form until a confirmed result.

mod draw;
mod operation;

use std::sync::Arc;

use gpui::{App, Context, Subscription, Task, Window};
use vessel_app_kit::{Editability, TextField};
use vessel_app_link::paseo::{
    projects::{
        DirectoryPath, ProjectId, WorkspaceId,
        creation::{
            AgentCreation, CreatedAgent, LaunchCatalog, LaunchPreset, LaunchWorkspace, ModeChoice,
            PresetKey, launch_catalog,
        },
    },
    transport::{PaseoConnection, PaseoGeneration},
};

use super::connection;
use crate::paseo::{PageContext, Selection};

pub(super) fn target(selection: &Selection) -> Option<LaunchWorkspace> {
    Some(LaunchWorkspace {
        project: ProjectId::try_from(selection.project_id.clone()?).ok()?,
        workspace: WorkspaceId::try_from(selection.workspace_id.clone()?).ok()?,
        directory: DirectoryPath::try_from(selection.workspace_cwd.clone()?).ok()?,
    })
}

pub(super) struct AgentLaunchForm {
    page: PageContext,
    workspace: LaunchWorkspace,
    generation: Option<PaseoGeneration>,
    catalog: Option<LaunchCatalog>,
    catalog_fault: Option<String>,
    catalog_task: Option<Task<()>>,
    preset: Option<PresetKey>,
    mode: ModeChoice,
    title: TextField,
    prompt: TextField,
    state: State,
    request: Option<Task<()>>,
    _selection: Subscription,
    _connection: Task<()>,
}

#[derive(Default)]
enum State {
    #[default]
    Draft,
    Rejected(String),
    Pending(Operation),
    Uncertain {
        intent: Arc<AgentCreation>,
        reason: String,
        recovery: Recovery,
    },
    Partial {
        agent: CreatedAgent,
        reason: String,
    },
    Created(CreatedAgent),
}

#[derive(Clone, Copy)]
enum Operation {
    Submit,
    Check,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Recovery {
    Check,
    SameIntent,
}

impl AgentLaunchForm {
    pub(super) fn new(
        page: PageContext,
        workspace: LaunchWorkspace,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) -> Self {
        let title = TextField::new(
            "Agent name (optional)",
            |_: &mut Self, _, _, _| {},
            window,
            cx,
        );
        title.set_accessible_label("Agent name", cx);
        let prompt = TextField::form_multiline(
            "Initial prompt (optional)",
            |_: &mut Self, _, _, _| {},
            window,
            cx,
        );
        let connection = connection::follow(&page.client, Self::connection_changed, cx);
        let selection = cx.observe(&page.selection, |this, _, cx| {
            this.load_on_demand(cx);
            cx.notify();
        });
        Self {
            page,
            workspace,
            generation: None,
            catalog: None,
            catalog_fault: None,
            catalog_task: None,
            preset: None,
            mode: ModeChoice::default(),
            title,
            prompt,
            state: State::Draft,
            request: None,
            _selection: selection,
            _connection: connection,
        }
    }

    fn connection_changed(&mut self, state: &PaseoConnection, cx: &mut Context<'_, Self>) {
        let generation = connection::generation(state);
        if self.generation != generation {
            self.generation = generation;
            self.catalog = None;
            self.catalog_task = None;
            self.catalog_fault = None;
            self.load_on_demand(cx);
        }
        cx.notify();
    }

    fn workspace_selected(&self, cx: &App) -> bool {
        let selected = self.page.selection.read(cx);
        selected.project_id.as_deref() == Some(self.workspace.project.as_str())
            && selected.workspace_id.as_deref() == Some(self.workspace.workspace.as_str())
            && selected.workspace_cwd.as_deref() == Some(self.workspace.directory.as_str())
    }

    fn active_generation(&self, cx: &App) -> Option<PaseoGeneration> {
        self.generation.filter(|generation| {
            self.workspace_selected(cx) && connection::is_current(&self.page.client, *generation)
        })
    }

    fn load_on_demand(&mut self, cx: &mut Context<'_, Self>) {
        if self.catalog.is_none() && self.catalog_fault.is_none() {
            self.refresh_catalog(cx);
        }
    }

    fn refresh_catalog(&mut self, cx: &mut Context<'_, Self>) {
        let Some(generation) = self.active_generation(cx) else {
            return;
        };
        if self.catalog_task.is_some() {
            return;
        }
        self.catalog = None;
        self.catalog_fault = None;
        let client = self.page.client.clone();
        let cwd = self.workspace.directory.clone();
        let request = self
            .page
            .runtime
            .spawn(async move { launch_catalog(&client, generation, &cwd).await });
        self.catalog_task = Some(cx.spawn(async move |this, cx| {
            let result = match request.await {
                Ok(result) => result.map_err(|error| error.to_string()),
                Err(_) => Err("Loading launch choices stopped.".to_owned()),
            };
            let _updated = this.update(cx, |this, cx| {
                if connection::is_current(&this.page.client, generation) {
                    this.catalog_task = None;
                    match result {
                        Ok(catalog) => this.catalog = Some(catalog),
                        Err(error) => this.catalog_fault = Some(error),
                    }
                    cx.notify();
                }
            });
        }));
        cx.notify();
    }

    fn chosen_preset(&self) -> Option<&LaunchPreset> {
        let key = self.preset.as_ref()?;
        self.catalog
            .as_ref()?
            .presets
            .iter()
            .find(|preset| &preset.key == key)
    }

    fn editable(&self) -> bool {
        matches!(self.state, State::Draft | State::Rejected(_))
    }

    fn choose_preset(&mut self, key: PresetKey, cx: &mut Context<'_, Self>) {
        if self.editable()
            && self.active_generation(cx).is_some()
            && self.preset.as_ref() != Some(&key)
        {
            self.preset = Some(key);
            self.mode = ModeChoice::Preset;
            cx.notify();
        }
    }

    fn choose_mode(&mut self, mode: ModeChoice, cx: &mut Context<'_, Self>) {
        if self.editable() && self.active_generation(cx).is_some() {
            self.mode = mode;
            cx.notify();
        }
    }

    fn set_editability(&self, cx: &mut App) {
        let editability = if self.editable() {
            Editability::Editable
        } else {
            Editability::ReadOnly
        };
        self.title.set_editability(editability, cx);
        self.prompt.set_editability(editability, cx);
    }

    fn reset(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        if matches!(self.state, State::Created(_) | State::Partial { .. }) {
            self.state = State::Draft;
            self.title.clear(window, cx);
            self.prompt.clear(window, cx);
            self.set_editability(cx);
            cx.notify();
        }
    }
}
