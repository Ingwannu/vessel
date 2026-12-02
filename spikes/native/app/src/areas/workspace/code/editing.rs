//! A file edited in the Files tab (Paseo's Source panel,
//! `file-panels/source/panel.tsx` `EditableTextFile`): the editor model's
//! steps carried out (a guarded save, a read, the 800 ms autosave), the
//! node's answers fed back, Overwrite, Reload (asked first when the buffer
//! has changes). The document owner decides when Back may release it.
//!
//! [Decision Log]
//! - Purpose: edit a file of the session's project where it is shown.
//! - Constraint: Paseo edits a file of at most 1 MiB on a desktop and
//!   shows every file read-only on a phone and any larger file read-only.
//!   The node's largest page is 1 MiB, so an editable file is read whole
//!   in one page; a file whose answer says there is more stays read-only.
//! - Choice: the model (`view::workspace::editor`) decides, this file does
//!   what it asks; the editor control is made on the next frame after the
//!   first read (answers come without a window), and a reload's text is put
//!   in the control the same way.
//! - Cost: the toolbar's line count walks the text on each frame the panel
//!   draws (a 1 MiB file: well under a millisecond).

use std::{rc::Rc, time::Duration};

use vessel_app_kit::code_editor::CodeEditor;
use vessel_app_kit::dialog::DialogState;
use vessel_app_kit::ui::{ClipboardItem, Context, Window};
use vessel_app_link::workspace::{Ask, FileAsk, Save};
use vessel_app_view::toasts::ToastTone;
use vessel_app_view::workspace::editor::{
    AUTOSAVE_MS, ConflictKind, EditorModel, EditorStatus, MAX_EDITABLE_BYTES, Read, Step, Written,
    wraps,
};
use vessel_app_view::workspace::problem::Problem;
use vessel_app_view::workspace::save::{SaveFailure, Saved};
use vessel_app_view::workspace::syntax::language_of;
use vessel_app_view::workspace::watch::Watch;
use vessel_proto::ErrorCode;
use vessel_proto::workspace::{FileContent, FileRead, ReadFile, RelPath, WorkspaceRoot};

use super::{Tab, line_syntax::ViewSyntax};
use crate::shell::Shell;

/// Identity shared with Source actions so a queued click cannot target a
/// different file or a reopened copy of this file.
#[derive(Clone)]
pub(super) struct Opening(Rc<()>);

/// A file being edited.
pub(super) struct Editing {
    pub(super) opening: Opening,
    pub(super) model: EditorModel,
    /// Made on the frame after the first read (it needs the window).
    pub(super) editor: Option<CodeEditor>,
    /// The caret's line and column and the selection's button.
    pub(super) status: Option<vessel_app_kit::ui::Entity<super::editor_status::Status>>,
    /// The model's text is newer than the control's (a reload).
    pub(super) stale: bool,
    /// A lost write receipt keeps the original buffer held locally.
    pub(super) save_unknown: bool,
    /// Bumped by every autosave set or stopped; a timer checks it.
    autosave: u64,
    /// Reload's question, made when first asked.
    pub(super) reload: Option<DialogState>,
}

impl Editing {
    pub(super) fn new() -> Self {
        Self {
            opening: Opening(Rc::new(())),
            model: EditorModel::new(),
            editor: None,
            status: None,
            stale: false,
            save_unknown: false,
            autosave: 0,
            reload: None,
        }
    }

    pub(super) fn can_copy_deleted_draft(&self) -> bool {
        self.model.modified() && matches!(self.model.conflict(), Some((ConflictKind::Deleted, _)))
    }
}

/// The read an editor asks for: the whole file in one page of at most
/// the editable size.
pub(super) fn whole_read(root: WorkspaceRoot, path: RelPath) -> ReadFile {
    ReadFile {
        root,
        path,
        offset: 0,
        limit: u32::try_from(MAX_EDITABLE_BYTES).ok(),
    }
}

impl Shell {
    fn editing(&mut self) -> Option<&mut Editing> {
        self.areas
            .workspace
            .code
            .files
            .viewer
            .as_mut()?
            .edit
            .as_mut()
    }

    pub(super) fn copy_deleted_draft(&mut self, opening: &Opening, cx: &mut Context<'_, Self>) {
        let panel = &self.areas.workspace.code;
        if !panel.open || panel.tab != Tab::Files {
            return;
        }
        let Some(editing) = panel
            .files
            .viewer
            .as_ref()
            .filter(|viewer| !viewer.look.previewing())
            .and_then(|viewer| viewer.edit.as_ref())
            .filter(|editing| {
                Rc::ptr_eq(&editing.opening.0, &opening.0) && editing.can_copy_deleted_draft()
            })
        else {
            return;
        };
        let Some(editor) = editing.editor.as_ref() else {
            return;
        };
        // A keystroke can already be in the live editor while its change
        // notification is still queued. Copy what the user can see.
        cx.write_to_clipboard(ClipboardItem::new_string(editor.text(cx)));
        self.toast(
            self.words().labels().editor_draft_copied,
            ToastTone::Copied,
            cx,
        );
    }

    pub(super) fn editor_retry(&mut self, opening: &Opening, cx: &mut Context<'_, Self>) {
        if !self.active_editor_admitted() {
            return;
        }
        let panel = &mut self.areas.workspace.code;
        if !panel.open || panel.tab != Tab::Files {
            return;
        }
        let Some(viewer) = panel.files.viewer.as_mut() else {
            return;
        };
        let Some(editing) = viewer.edit.as_mut().filter(|editing| {
            Rc::ptr_eq(&editing.opening.0, &opening.0)
                && editing.model.status() == EditorStatus::Failed
        }) else {
            return;
        };
        if viewer.watch.stopped() {
            viewer.watch = Watch::default();
        }
        let step = editing.model.retry_failed_read();
        self.run_step(step, cx);
    }

    /// Carry out what the model asked.
    fn run_step(&mut self, step: Step, cx: &mut Context<'_, Self>) {
        match step {
            Step::None => {}
            Step::Write { .. } | Step::Read { .. } => self.send_step(step),
            Step::Autosave => self.set_autosave(cx),
            Step::StopAutosave => {
                if let Some(editing) = self.editing() {
                    editing.autosave = editing.autosave.wrapping_add(1);
                }
            }
        }
        cx.notify();
    }

    /// Send a write or a read the model asked for (no frame is needed).
    fn send_step(&mut self, step: Step) {
        let panel = &self.areas.workspace.code;
        let Some((machine, root)) = panel
            .root()
            .map(|(machine, root)| (machine.to_owned(), *root))
        else {
            return;
        };
        let Some(path) = panel
            .files
            .viewer
            .as_ref()
            .map(|viewer| viewer.path.clone())
        else {
            return;
        };
        match step {
            Step::Write { text, base, .. } => self.ask(
                &machine,
                Ask::File(FileAsk::Save(Save {
                    root,
                    path,
                    text,
                    base,
                })),
            ),
            Step::Read { .. } => self.send_document_read(&machine, whole_read(root, path)),
            Step::None | Step::Autosave | Step::StopAutosave => {}
        }
    }

    pub(super) fn set_autosave(&mut self, cx: &mut Context<'_, Self>) {
        let Some(viewer) = self.areas.workspace.code.files.viewer.as_mut() else {
            return;
        };
        let instance = viewer.document.instance;
        let Some(editing) = viewer.edit.as_mut() else {
            return;
        };
        editing.autosave = editing.autosave.wrapping_add(1);
        let wait = editing.autosave;
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(AUTOSAVE_MS))
                .await;
            let _gone = this.update(cx, |shell, cx| {
                if !shell.active_editor_admitted() {
                    return;
                }
                let Some(viewer) = shell
                    .areas
                    .workspace
                    .code
                    .files
                    .viewer
                    .as_mut()
                    .filter(|viewer| viewer.document.instance == instance)
                else {
                    return;
                };
                let Some(editing) = viewer.edit.as_mut().filter(|editing| {
                    editing.autosave == wait
                        && !editing.save_unknown
                        && editing.model.writing().is_none()
                }) else {
                    return;
                };
                let step = editing.model.save();
                shell.run_step(step, cx);
            });
        })
        .detach();
    }

    /// Mirrors an accepted edit from the opening's live control.
    pub(super) fn editor_changed(&mut self, cx: &mut Context<'_, Self>) {
        let Some(editing) = self.editing() else {
            return;
        };
        let Some(text) = editing.editor.as_ref().map(|editor| editor.text(cx)) else {
            return;
        };
        let step = editing.model.edit(&text);
        self.run_step(step, cx);
    }

    /// A read of the file being edited came back. `false` when the file
    /// cannot be edited (binary, or larger than a page): the caller shows
    /// it read-only.
    pub(in crate::areas::workspace) fn editing_read(
        &mut self,
        result: &Result<FileRead, Problem>,
        cx: &mut Context<'_, Self>,
    ) -> bool {
        let words = self.words();
        let Some(editing) = self.editing() else {
            return false;
        };
        let first = editing.editor.is_none();
        let read = match result {
            Ok(read) => match &read.content {
                FileContent::Text { text, next: None }
                    if read.version.size <= MAX_EDITABLE_BYTES =>
                {
                    Read::Text(text.clone(), read.version.clone())
                }
                FileContent::Text { .. } | FileContent::Binary | FileContent::Unknown => {
                    if first {
                        return false;
                    }
                    Read::Failed(words.labels().read_failed.to_owned())
                }
            },
            Err(problem) if problem.code() == Some(ErrorCode::NotFound) => Read::Deleted,
            Err(problem) => Read::Failed(words.problem(problem)),
        };
        let before = editing.model.content().to_owned();
        let sequence = editing.model.reading();
        let step = editing.model.read(sequence, read);
        editing.stale = editing.editor.is_some() && editing.model.content() != before;
        self.run_step(step, cx);
        true
    }

    /// The node answered a save of `path`.
    pub(in crate::areas::workspace) fn editor_saved(
        &mut self,
        root: &WorkspaceRoot,
        path: &RelPath,
        saved: Saved,
        cx: &mut Context<'_, Self>,
    ) {
        let words = self.words();
        let panel = &self.areas.workspace.code;
        let ours = panel.root().is_some_and(|(_, at)| at == root)
            && panel
                .files
                .viewer
                .as_ref()
                .is_some_and(|viewer| &viewer.path == path);
        if !ours {
            return;
        }
        let Some(editing) = self.editing() else {
            return;
        };
        let Some(sequence) = editing.model.writing() else {
            return;
        };
        if matches!(&saved, Saved::Failed(SaveFailure::Call(Problem::Gone(_)))) {
            editing.save_unknown = true;
        }
        let written = match saved {
            Saved::Saved(version) => Written::Saved(version),
            Saved::Conflict { disk: Some(_), .. } => Written::Changed,
            Saved::Conflict { disk: None, .. } => Written::Deleted,
            Saved::Failed(failure) => Written::Failed(words.save_failure(&failure)),
        };
        let step = editing.model.saved(sequence, written);
        self.run_step(step, cx);
    }

    /// Overwrite the file that changed on disk with the buffer.
    pub(super) fn editor_overwrite(&mut self, cx: &mut Context<'_, Self>) {
        if !self.active_editor_admitted() {
            return;
        }
        let Some(editing) = self
            .editing()
            .filter(|editing| !editing.save_unknown && editing.model.writing().is_none())
        else {
            return;
        };
        let step = editing.model.overwrite();
        self.run_step(step, cx);
    }

    /// Reload: at once for a clean buffer, else after Paseo's question.
    pub(super) fn editor_reload(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        if !self.active_editor_admitted() {
            return;
        }
        let Some(editing) = self
            .editing()
            .filter(|editing| !editing.save_unknown && editing.model.writing().is_none())
        else {
            return;
        };
        if editing.model.modified() {
            let dialog = editing.reload.get_or_insert_with(|| DialogState::new(cx));
            dialog.focus(window, cx);
            cx.notify();
            return;
        }
        let step = editing.model.reload();
        self.run_step(step, cx);
    }

    /// Reload's question answered: take the disk's file, or keep editing.
    pub(super) fn editor_reload_answered(&mut self, reload: bool, cx: &mut Context<'_, Self>) {
        let reload = reload && self.active_editor_admitted();
        let Some(editing) = self.editing() else {
            return;
        };
        let asked = editing.reload.take().is_some();
        let step = if asked && reload && !editing.save_unknown && editing.model.writing().is_none()
        {
            editing.model.reload()
        } else {
            Step::None
        };
        self.run_step(step, cx);
    }

    /// Make the editor control after the first read, or put a reload's
    /// text in it (both need the window, which an answer does not carry).
    pub(super) fn editor_frame(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        let Some(viewer) = self.areas.workspace.code.files.viewer.as_mut() else {
            return;
        };
        let language = language_of(viewer.path.as_str());
        let wrap = wraps(viewer.path.as_str());
        let Some(editing) = viewer.edit.as_mut() else {
            return;
        };
        if editing.model.version().is_none() {
            return;
        }
        let goto = viewer.goto.take();
        if let Some(editor) = editing.editor.as_ref() {
            if editing.stale {
                editing.stale = false;
                editor.set_text(editing.model.content(), window, cx);
            }
            if let Some(line) = goto {
                editor.reveal_line(line, window, cx);
            }
            return;
        }
        let instance = viewer.document.instance;
        let editor = CodeEditor::new(
            editing.model.content(),
            ViewSyntax(language),
            move |shell: &mut Self, _window, cx| {
                if shell
                    .areas
                    .workspace
                    .code
                    .files
                    .viewer
                    .as_ref()
                    .is_some_and(|viewer| viewer.document.instance == instance)
                {
                    shell.editor_changed(cx);
                }
            },
            window,
            cx,
        );
        if wrap {
            editor.set_wrapping(true, window, cx);
        }
        if let Some(line) = goto {
            editor.reveal_line(line, window, cx);
        }
        let status = super::editor_status::Status::new(editor.clone(), cx);
        let Some(editing) = viewer.edit.as_mut() else {
            return;
        };
        editing.editor = Some(editor);
        editing.status = Some(status);
        cx.notify();
    }
}
