//! One Source editor per selected workspace, with explicit conditional saves.

use gpui::{
    AnyElement, App, Context, IntoElement as _, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, Window, div, px,
};
use vessel_app_kit::code_editor::{CodeEditor, EditorRevision};
use vessel_app_kit::theme::spacing;
use vessel_app_kit::{Tokens, Type, TypeExt as _, outline_button};
use vessel_app_link::paseo::files::{FilesError, MAX_TEXT_BYTES, Preview, Revision};
use vessel_app_view::workspace::{editor::wraps, syntax::language_of};
use vessel_proto::workspace::RelPath;

use super::{
    FilesPage, Scope, Workspace, note,
    os_actions::{self, FileLocation},
};
use crate::areas::workspace::ViewSyntax;

pub(super) struct Document {
    opening: u64,
    path: RelPath,
    state: State,
}

enum State {
    Loading,
    Failed(FilesError),
    Binary,
    Editing(Editor),
}

struct Editor {
    control: CodeEditor,
    saved: EditorRevision,
    revision: Revision,
    saving: bool,
    error: Option<FilesError>,
}

impl Editor {
    fn dirty(&self, cx: &App) -> bool {
        self.control.revision(cx) != self.saved
    }
}

impl Document {
    pub(super) const fn opening(&self) -> u64 {
        self.opening
    }

    pub(super) fn location(&self, cx: &App) -> Option<FileLocation> {
        let State::Editing(editor) = &self.state else {
            return None;
        };
        let (line, column) = editor.control.cursor(cx);
        let (line, column) = editor
            .control
            .selected_lines(cx)
            .map_or((line, Some(column)), |(first, _)| (first, None));
        Some(FileLocation {
            path: self.path.clone(),
            line,
            column,
        })
    }

    pub(super) fn retain_on_switch(&self, cx: &App) -> bool {
        match &self.state {
            State::Editing(editor) => {
                editor.saving
                    || editor.dirty(cx)
                    || editor.error == Some(FilesError::SaveUnconfirmed)
            }
            State::Loading | State::Failed(_) | State::Binary => false,
        }
    }

    pub(super) fn interrupted_read(&mut self) {
        if matches!(self.state, State::Loading) {
            self.state = State::Failed(FilesError::Unavailable);
        }
    }
}

impl FilesPage {
    pub(super) fn open_path(
        &mut self,
        path: RelPath,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let Some(scope) = self.scope(cx) else { return };
        if self.documents.contains_key(&scope.workspace) {
            return;
        }
        self.open_document(scope, path, window, cx);
    }

    fn open_document(
        &mut self,
        scope: Scope,
        path: RelPath,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        self.next_opening = self.next_opening.wrapping_add(1);
        let opening = self.next_opening;
        let _previous = self.documents.insert(
            scope.workspace.clone(),
            Document {
                opening,
                path: path.clone(),
                state: State::Loading,
            },
        );
        cx.notify();

        let client = self.page.client.clone();
        let request = scope.clone();
        let request_path = path.clone();
        let task = self.page.runtime.spawn(async move {
            request
                .workspace
                .directory
                .read(&client, request.generation, &request_path)
                .await
        });
        cx.spawn_in(window, async move |this, cx| {
            let result = task.await.unwrap_or(Err(FilesError::Unavailable));
            let _gone = this.update_in(cx, |this, window, cx| {
                if this.scope(cx).as_ref() != Some(&scope) {
                    return;
                }
                let Some(document) = this
                    .documents
                    .get_mut(&scope.workspace)
                    .filter(|document| document.opening == opening)
                else {
                    return;
                };
                document.state = match result {
                    Ok(Preview::Text { text, revision }) => {
                        let control = CodeEditor::new(
                            &text,
                            ViewSyntax(language_of(path.as_str())),
                            |_owner, _window, cx| cx.notify(),
                            window,
                            cx,
                        );
                        control.set_wrapping(wraps(path.as_str()), window, cx);
                        let saved = control.revision(cx);
                        State::Editing(Editor {
                            control,
                            saved,
                            revision,
                            saving: false,
                            error: None,
                        })
                    }
                    Ok(Preview::Binary) => State::Binary,
                    Err(error) => State::Failed(error),
                };
                cx.notify();
            });
        })
        .detach();
    }

    fn close_document(
        &mut self,
        workspace: &Workspace,
        opening: u64,
        discard: bool,
        cx: &mut Context<'_, Self>,
    ) {
        if !self.workspace_is_current(workspace, cx) {
            return;
        }
        let Some(document) = self
            .documents
            .get(workspace)
            .filter(|document| document.opening == opening)
        else {
            return;
        };
        if let State::Editing(editor) = &document.state
            && (editor.saving || (!discard && document.retain_on_switch(cx)))
        {
            return;
        }
        let _closed = self.documents.remove(workspace);
        cx.notify();
    }

    fn retry_document(
        &mut self,
        workspace: &Workspace,
        opening: u64,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let Some(scope) = self.scope(cx).filter(|scope| &scope.workspace == workspace) else {
            return;
        };
        let Some(document) = self.documents.get(workspace).filter(|document| {
            document.opening == opening && matches!(document.state, State::Failed(_))
        }) else {
            return;
        };
        self.open_document(scope, document.path.clone(), window, cx);
    }

    fn save_document(&mut self, workspace: &Workspace, opening: u64, cx: &mut Context<'_, Self>) {
        let Some(scope) = self.scope(cx).filter(|scope| &scope.workspace == workspace) else {
            return;
        };
        let Some(document) = self
            .documents
            .get_mut(workspace)
            .filter(|document| document.opening == opening)
        else {
            return;
        };
        let State::Editing(editor) = &mut document.state else {
            return;
        };
        if editor.saving || !editor.dirty(cx) || editor.error == Some(FilesError::Conflict) {
            return;
        }
        let text = editor.control.text(cx);
        if text.len() > MAX_TEXT_BYTES {
            editor.error = Some(FilesError::TooLarge);
            cx.notify();
            return;
        }
        let submitted = editor.control.revision(cx);
        let revision = editor.revision.clone();
        let path = document.path.clone();
        editor.saving = true;
        editor.error = None;
        cx.notify();

        // The join belongs to the original document even if navigation hides
        // it. Losing an acknowledgement never triggers another write.
        let client = self.page.client.clone();
        let request = scope.clone();
        let task = self.page.runtime.spawn(async move {
            request
                .workspace
                .directory
                .save(&client, request.generation, &path, &revision, &text)
                .await
        });
        cx.spawn(async move |this, cx| {
            let result = task.await.unwrap_or(Err(FilesError::SaveUnconfirmed));
            let _gone = this.update(cx, |this, cx| {
                let Some(document) = this
                    .documents
                    .get_mut(&scope.workspace)
                    .filter(|document| document.opening == opening)
                else {
                    return;
                };
                let State::Editing(editor) = &mut document.state else {
                    return;
                };
                editor.saving = false;
                match result {
                    Ok(revision) => {
                        editor.revision = revision;
                        editor.saved = submitted;
                    }
                    Err(error) => editor.error = Some(error),
                }
                cx.notify();
            });
        })
        .detach();
    }
}

pub(super) fn render(
    page: &FilesPage,
    document: &Document,
    tokens: &Tokens,
    cx: &mut Context<'_, FilesPage>,
) -> AnyElement {
    let Some(workspace) = page.workspace().cloned() else {
        return div().into_any_element();
    };
    let opening = document.opening;
    let retain = document.retain_on_switch(cx);
    let busy = matches!(&document.state, State::Editing(editor) if editor.saving);
    let connected = page.scope(cx).is_some();
    let back_label = if retain { "Discard draft" } else { "Back" };
    let back =
        outline_button("paseo-files-back", back_label, !busy, tokens).on_click(cx.listener({
            let workspace = workspace.clone();
            move |page, _event, _window, cx| page.close_document(&workspace, opening, retain, cx)
        }));
    let toolbar = div()
        .flex()
        .items_center()
        .gap(px(spacing::S2))
        .p(px(spacing::S2))
        .border_b_1()
        .border_color(tokens.neutral.border)
        .child(back)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .type_(Type::Body)
                .child(document.path.as_str().to_owned()),
        );
    let frame = div().flex().flex_col().size_full().min_h_0().min_w_0();

    match &document.state {
        State::Loading => frame.child(toolbar).child(note("Opening file…", tokens)),
        State::Failed(error) => frame
            .child(toolbar.child(
                outline_button("paseo-files-read-retry", "Retry", connected, tokens).on_click(
                    cx.listener(move |page, _event, window, cx| {
                        page.retry_document(&workspace, opening, window, cx);
                    }),
                ),
            ))
            .child(note(error.to_string(), tokens)),
        State::Binary => frame
            .child(toolbar)
            .child(note("This file has no text preview.", tokens)),
        State::Editing(editor) => {
            let dirty = editor.dirty(cx);
            let can_save =
                connected && dirty && !busy && editor.error != Some(FilesError::Conflict);
            let save_label = if busy { "Saving…" } else { "Save" };
            let save = outline_button("paseo-files-save", save_label, can_save, tokens).on_click(
                cx.listener(move |page, _event, _window, cx| {
                    page.save_document(&workspace, opening, cx);
                }),
            );
            let status = if let Some(error) = editor.error {
                Some(error.to_string())
            } else if !connected {
                Some("Waiting for the workspace daemon.".to_owned())
            } else if dirty && !busy {
                Some("Unsaved changes".to_owned())
            } else {
                None
            };
            frame
                .child(toolbar.child(save))
                .children(os_actions::controls(page, Some(opening), tokens, cx))
                .children(status.map(|status| note(status, tokens)))
                .child(
                    div()
                        .flex_1()
                        .min_h_0()
                        .min_w_0()
                        .child(editor.control.element(tokens, cx)),
                )
        }
    }
    .into_any_element()
}
