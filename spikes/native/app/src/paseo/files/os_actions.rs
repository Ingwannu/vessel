//! Files owns the intent and retained document. The desktop entry capability
//! owns local authority, registry verification and the OS handoff.

use std::path::PathBuf;

use gpui::{
    App, AsyncWindowContext, Context, GraphicalEnvironment, ParentElement as _, PathPromptOptions,
    StatefulInteractiveElement as _, Styled as _, WeakEntity, Window, div, px,
};
use tokio::runtime::Handle;
use vessel_app_kit::{Tokens, outline_button, theme::spacing};
use vessel_app_view::{open_targets::TargetId, prefs::PreferenceChange};
use vessel_proto::workspace::RelPath;

use super::{FilesPage, Scope, note};
use crate::paseo::{
    desktop_entry::workspace::{Problem, WorkspaceAction},
    settings::local_preferences,
};

/// Pending native action and feedback owned by this Files mount.
#[derive(Default)]
pub(super) struct State {
    active: Option<Intent>,
    pending: bool,
    problem: Option<Problem>,
    choices: Vec<TargetId>,
}

#[derive(Clone)]
struct Intent {
    access: WorkspaceAction,
    scope: Scope,
    opening: Option<u64>,
}

enum Action {
    Editor(Option<FileLocation>),
    Folder,
    ChooseEditor,
    PickFile,
}

/// The exact File editor location read at the point of the user's click.
pub(super) struct FileLocation {
    pub path: RelPath,
    pub line: u32,
    pub column: Option<u32>,
}

enum Receipt {
    Finished,
    Choices(Vec<TargetId>),
}

impl FilesPage {
    fn os_intent(&self, opening: Option<u64>, cx: &App) -> Option<Intent> {
        let scope = self.scope(cx)?;
        let selected = self.page.selection.read(cx);
        let access = self.page.local_desktop.as_ref()?.capture(
            &self.page.client,
            scope.generation,
            selected.project_id.as_deref()?,
            &scope.workspace.id,
            selected.workspace_cwd.as_deref()?,
        )?;
        let intent = Intent {
            access,
            scope,
            opening,
        };
        self.os_current(&intent, cx).then_some(intent)
    }

    fn os_current(&self, intent: &Intent, cx: &App) -> bool {
        intent.access.current().is_ok()
            && self.scope(cx).as_ref() == Some(&intent.scope)
            && self
                .documents
                .get(&intent.scope.workspace)
                .map(super::document::Document::opening)
                == intent.opening
    }

    fn perform_os(
        &mut self,
        action: Action,
        intent: Intent,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        if self.os_actions.pending || !self.os_current(&intent, cx) {
            return;
        }
        let editor = preferred(&intent, cx);
        let runtime = self.page.runtime.clone();
        let environment = cx.graphical_environment();
        self.os_actions = State {
            active: Some(intent.clone()),
            pending: true,
            ..State::default()
        };
        cx.notify();

        cx.spawn_in(window, async move |this, cx| {
            let result = run_os(action, &intent, editor, environment, &runtime, &this, cx).await;
            let _updated = this.update(cx, |page, cx| {
                page.os_actions.pending = false;
                if page.os_current(&intent, cx) {
                    match result {
                        Ok(Receipt::Choices(choices)) if choices.is_empty() => {
                            page.os_actions.problem = Some(Problem::EditorUnavailable);
                        }
                        Ok(Receipt::Choices(choices)) => page.os_actions.choices = choices,
                        Ok(Receipt::Finished) | Err(Problem::Stale) => {}
                        Err(problem) => page.os_actions.problem = Some(problem),
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn choose_os_editor(&mut self, editor: TargetId, cx: &mut Context<'_, Self>) {
        let Some(intent) = self.os_actions.active.as_ref() else {
            return;
        };
        if !self.os_current(intent, cx) || !self.os_actions.choices.contains(&editor) {
            return;
        }
        let (server, project) = intent.access.preference_key();
        local_preferences::request_change(
            PreferenceChange::PaseoEditor {
                server: server.to_owned(),
                project: project.to_owned(),
                editor: editor.id().to_owned(),
            },
            &self.page.runtime,
            cx,
        );
        self.os_actions.choices.clear();
        cx.notify();
    }

    fn open_document_editor(
        &mut self,
        intent: Intent,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let Some(file) = self
            .workspace()
            .and_then(|workspace| self.documents.get(workspace))
            .filter(|document| Some(document.opening()) == intent.opening)
            .and_then(|document| document.location(cx))
        else {
            return;
        };
        self.perform_os(Action::Editor(Some(file)), intent, window, cx);
    }
}

async fn run_os(
    action: Action,
    intent: &Intent,
    editor: Option<TargetId>,
    environment: Option<GraphicalEnvironment>,
    runtime: &Handle,
    page: &WeakEntity<FilesPage>,
    cx: &mut AsyncWindowContext,
) -> Result<Receipt, Problem> {
    verify_registration(intent, runtime).await?;
    if !page
        .update(cx, |page, cx| page.os_current(intent, cx))
        .unwrap_or(false)
    {
        return Err(Problem::Stale);
    }
    if matches!(action, Action::PickFile) {
        return pick_file(intent, runtime, page, cx).await;
    }
    let access = intent.access.clone();
    runtime
        .spawn_blocking(move || match action {
            Action::Editor(file) => {
                access.open_editor(
                    editor,
                    file.as_ref().map(|file| &file.path),
                    file.as_ref().map(|file| file.line),
                    file.as_ref().and_then(|file| file.column),
                )?;
                Ok(Receipt::Finished)
            }
            Action::Folder => {
                access.open_folder(environment)?;
                Ok(Receipt::Finished)
            }
            Action::ChooseEditor => access.editors().map(Receipt::Choices),
            Action::PickFile => Err(Problem::Stale),
        })
        .await
        .map_err(Problem::LaunchTask)?
}

async fn pick_file(
    intent: &Intent,
    runtime: &Handle,
    page: &WeakEntity<FilesPage>,
    cx: &mut AsyncWindowContext,
) -> Result<Receipt, Problem> {
    let access = intent.access.clone();
    let root = runtime
        .spawn_blocking(move || access.root())
        .await
        .map_err(Problem::PickerTask)??;
    let selected = page
        .update(cx, |page, cx| {
            page.os_current(intent, cx).then(|| {
                cx.prompt_for_paths(PathPromptOptions {
                    files: true,
                    directories: false,
                    multiple: false,
                    prompt: Some("Choose workspace file".into()),
                })
            })
        })
        .map_err(|_released| Problem::Stale)?
        .ok_or(Problem::Stale)?;
    if let Some(paths) = selected
        .await
        .map_err(|_disconnected| Problem::PickerClosed)?
        // The platform error may include the selected path.
        .map_err(|_platform| Problem::PickerFailed)?
    {
        let path = finish_pick(paths, root, intent, runtime).await?;
        let _updated = page.update_in(cx, |page, window, cx| {
            if page.os_current(intent, cx) {
                page.open_path(path, window, cx);
            }
        });
    }
    Ok(Receipt::Finished)
}

async fn verify_registration(intent: &Intent, runtime: &Handle) -> Result<(), Problem> {
    let access = intent.access.clone();
    runtime
        .spawn(async move { access.verify_registration().await })
        .await
        .map_err(Problem::RegistryTask)?
}

async fn finish_pick(
    paths: Vec<PathBuf>,
    root: PathBuf,
    intent: &Intent,
    runtime: &Handle,
) -> Result<RelPath, Problem> {
    let Ok([path]) = <[PathBuf; 1]>::try_from(paths) else {
        return Err(Problem::Refused);
    };
    verify_registration(intent, runtime).await?;
    let access = intent.access.clone();
    runtime
        .spawn_blocking(move || access.chosen_file(&root, &path))
        .await
        .map_err(Problem::PickerTask)?
}

fn preferred(intent: &Intent, cx: &App) -> Option<TargetId> {
    let (server, project) = intent.access.preference_key();
    local_preferences::preferences(cx)?
        .paseo_editors
        .get(server, project)
}

/// Native controls appear only for the authenticated local workspace.
pub(super) fn controls(
    page: &FilesPage,
    opening: Option<u64>,
    tokens: &Tokens,
    cx: &mut Context<'_, FilesPage>,
) -> Option<gpui::Div> {
    let intent = page.os_intent(opening, cx)?;
    let enabled = !page.os_actions.pending;
    let choice = preferred(&intent, cx).map_or_else(
        || "Choose editor".to_owned(),
        |editor| format!("Editor: {}", editor.label()),
    );
    let choose_intent = intent.clone();
    let choose = outline_button("paseo-files-choose-editor", choice, enabled, tokens).on_click(
        cx.listener(move |page, _, window, cx| {
            page.perform_os(Action::ChooseEditor, choose_intent.clone(), window, cx);
        }),
    );
    let row = div()
        .flex()
        .flex_wrap()
        .px(px(spacing::S2))
        .gap(px(spacing::S2))
        .child(choose);
    if opening.is_some() {
        let edit = outline_button("paseo-files-open-editor", "Open in editor", enabled, tokens)
            .on_click(cx.listener(move |page, _, window, cx| {
                page.open_document_editor(intent.clone(), window, cx);
            }));
        return Some(row.child(edit));
    }
    let editor_intent = intent.clone();
    let edit = outline_button(
        "paseo-files-open-root-editor",
        "Open workspace in editor",
        enabled,
        tokens,
    )
    .on_click(cx.listener(move |page, _, window, cx| {
        page.perform_os(Action::Editor(None), editor_intent.clone(), window, cx);
    }));
    let folder_intent = intent.clone();
    let folder = outline_button(
        "paseo-files-open-folder",
        "Open workspace folder",
        enabled,
        tokens,
    )
    .on_click(cx.listener(move |page, _, window, cx| {
        page.perform_os(Action::Folder, folder_intent.clone(), window, cx);
    }));
    let picker = outline_button("paseo-files-pick", "Choose local file", enabled, tokens).on_click(
        cx.listener(move |page, _, window, cx| {
            page.perform_os(Action::PickFile, intent.clone(), window, cx);
        }),
    );
    Some(row.child(edit).child(folder).child(picker))
}

/// Show feedback only while its originating workspace or document is still visible.
pub(super) fn feedback(
    page: &FilesPage,
    tokens: &Tokens,
    cx: &mut Context<'_, FilesPage>,
) -> Option<gpui::Div> {
    let intent = page.os_actions.active.as_ref()?;
    if !page.os_current(intent, cx) {
        return None;
    }
    if let Some(problem) = &page.os_actions.problem {
        return Some(note(problem.to_string(), tokens));
    }
    if page.os_actions.choices.is_empty() {
        return None;
    }
    Some(
        div()
            .flex()
            .flex_wrap()
            .p(px(spacing::S2))
            .gap(px(spacing::S2))
            .children(page.os_actions.choices.iter().copied().map(|editor| {
                outline_button(editor.id(), editor.label(), true, tokens)
                    .on_click(cx.listener(move |page, _, _, cx| page.choose_os_editor(editor, cx)))
            })),
    )
}
