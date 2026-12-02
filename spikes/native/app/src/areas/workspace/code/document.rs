//! The Files controller's exact opening and its local Back confirmation.
//! Closing a presentation cannot settle an outstanding write.

use vessel_app_kit::code_editor::EditorRevision;
use vessel_app_kit::dialog::DialogState;
use vessel_app_kit::ui::{Context, Window};
use vessel_app_view::workspace::{
    editor::EditorStatus, file_scope::FileScope, file_ticket::FileTicket,
};

use super::{CodePanel, Place, Viewer};
use crate::shell::Shell;
use vessel_proto::workspace::WorkspaceRoot;

pub(super) struct Document {
    pub(super) instance: FileTicket,
    pub(super) scope: Option<FileScope>,
    pub(super) reads: usize,
    pub(super) close: Option<Close>,
    pub(super) resumed_watch: Option<super::watch::Resumed>,
}

impl Document {
    pub(super) const fn new(instance: FileTicket, scope: Option<FileScope>) -> Self {
        Self {
            instance,
            scope,
            reads: 0,
            close: None,
            resumed_watch: None,
        }
    }
}

impl CodePanel {
    pub(super) fn root(&self) -> Option<(&str, &WorkspaceRoot)> {
        let target = self.target.as_ref()?;
        match &target.place {
            Place::Root(root) => Some((target.machine.as_str(), root)),
            Place::Reading | Place::Outside | Place::Failed(_) => None,
        }
    }

    pub(super) fn file_scope(&self, root: WorkspaceRoot) -> Option<FileScope> {
        let receipt = self.target.as_ref()?.receipt.as_ref()?;
        receipt
            .current()
            .then(|| FileScope::new(receipt.context.clone(), root))
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct CloseKey {
    document: FileTicket,
    prompt: FileTicket,
    revision: EditorRevision,
}

pub(super) struct Close {
    pub(super) key: CloseKey,
    pub(super) dialog: DialogState,
}

impl Viewer {
    /// Observe the input engine before accepting a transition. Its change
    /// event can still be queued when a mouse action reaches the owner.
    pub(super) fn sync_draft(&mut self, cx: &Context<'_, Shell>) -> Option<EditorRevision> {
        let editing = self.edit.as_mut()?;
        let editor = editing.editor.as_ref()?;
        if !editing.stale {
            let _step = editing.model.edit(&editor.text(cx));
        }
        Some(editor.revision(cx))
    }

    fn close_blocked(&self) -> bool {
        self.document.reads != 0
            || self.edit.as_ref().is_some_and(|editing| {
                editing.stale
                    || editing.reload.is_some()
                    || editing.model.writing().is_some()
                    || editing.save_unknown
            })
    }

    fn modified(&self) -> bool {
        self.edit
            .as_ref()
            .is_some_and(|editing| editing.model.modified())
    }

    pub(super) fn replaceable(&self, cx: &Context<'_, Shell>) -> bool {
        self.document.close.is_none()
            && !self.close_blocked()
            && !self.modified()
            && !self.edit.as_ref().is_some_and(|editing| {
                editing
                    .editor
                    .as_ref()
                    .is_some_and(|editor| editor.text(cx) != editing.model.content())
            })
    }
}

impl Shell {
    /// Drop another machine's legacy File I/O before the owner checks its
    /// root and path.
    pub(in crate::areas::workspace) fn file_answer_is_ours(&self, machine: &str) -> bool {
        let panel = &self.areas.workspace.code;
        let Some(viewer) = panel.files.viewer.as_ref() else {
            return false;
        };
        viewer.document.scope.as_ref().map_or_else(
            || panel.root().is_some_and(|(name, _)| name == machine),
            |scope| scope.connection().machine().as_str() == machine,
        )
    }

    pub(super) fn active_editor_admitted(&self) -> bool {
        let panel = &self.areas.workspace.code;
        let Some(viewer) = panel.files.viewer.as_ref() else {
            return false;
        };
        viewer.document.close.is_none()
            && viewer.document.scope.as_ref().is_some_and(|original| {
                panel
                    .root()
                    .is_some_and(|(_, root)| panel.file_scope(*root).as_ref() == Some(original))
            })
    }

    /// The Back control for the displayed opening. Clean, settled openings
    /// can close immediately; an unsaved draft requires its own decision.
    pub(super) fn file_back(
        &mut self,
        instance: FileTicket,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let panel = &mut self.areas.workspace.code;
        let Some(viewer) = panel
            .files
            .viewer
            .as_mut()
            .filter(|viewer| viewer.document.instance == instance)
        else {
            return;
        };
        if viewer.close_blocked() || viewer.document.close.is_some() {
            return;
        }
        let revision = viewer.sync_draft(cx);
        if !viewer.modified() {
            panel.files.viewer = None;
        } else if let (Some(revision), Ok(prompt)) = (revision, panel.tickets.issue()) {
            let dialog = DialogState::new(cx);
            dialog.focus(window, cx);
            viewer.document.close = Some(Close {
                key: CloseKey {
                    document: instance,
                    prompt,
                    revision,
                },
                dialog,
            });
        }
        cx.notify();
    }

    /// Only the displayed prompt can discard its opening's accepted text.
    pub(super) fn file_back_answered(
        &mut self,
        key: CloseKey,
        discard: bool,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let panel = &mut self.areas.workspace.code;
        let Some(viewer) = panel
            .files
            .viewer
            .as_mut()
            .filter(|viewer| viewer.document.instance == key.document)
        else {
            return;
        };
        if !viewer
            .document
            .close
            .as_ref()
            .is_some_and(|close| close.key == key)
        {
            return;
        }
        let revision = viewer.sync_draft(cx);
        let discard = discard && revision == Some(key.revision) && !viewer.close_blocked();
        if let Some(close) = viewer.document.close.take() {
            close.dialog.dismissed(window, cx);
        }
        if discard {
            panel.files.viewer = None;
        } else if viewer
            .edit
            .as_ref()
            .is_some_and(|editing| editing.model.status() == EditorStatus::Dirty)
        {
            self.set_autosave(cx);
        }
        cx.notify();
    }
}
