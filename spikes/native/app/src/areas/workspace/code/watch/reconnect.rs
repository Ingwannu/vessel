//! The retained viewer may observe its original checkout on a new admission.
//! The read receipt does not transfer the original document's write authority.

use std::time::Instant;

use vessel_app_kit::ui::Context;
use vessel_app_link::Command;
use vessel_app_link::workspace::code_source::{FileObservation, FileWatch, Request};
use vessel_app_view::workspace::file_scope::FileScope;
use vessel_app_view::workspace::problem::Problem;
use vessel_app_view::workspace::watch::{Answered, ReadAnchor};
use vessel_proto::ErrorCode;
use vessel_proto::workspace::{FileRead, ReadFile};

use super::{Shell, Tab, rest_watch};

pub(in crate::areas::workspace::code) struct Resumed {
    scope: FileScope,
    verified: bool,
    pending: Option<FileWatch>,
}

impl Shell {
    pub(in crate::areas::workspace::code) fn watch_scope_current(&self, scope: &FileScope) -> bool {
        self.fleet
            .machines
            .iter()
            .any(|machine| machine.connection_context().as_ref() == Some(scope.connection()))
    }

    /// An alias-only read can drain the original opening after it retires.
    /// It cannot put older content over a future scoped snapshot.
    pub(in crate::areas::workspace::code) fn ignore_retired_file_read(&mut self) -> bool {
        let viewer = &self.areas.workspace.code.files.viewer;
        let retired = viewer
            .as_ref()
            .and_then(|viewer| viewer.document.scope.as_ref())
            .is_some_and(|scope| !self.watch_scope_current(scope));
        if retired {
            if let Some(viewer) = &mut self.areas.workspace.code.files.viewer {
                viewer.document.reads = viewer.document.reads.saturating_sub(1);
            }
            self.code_watch();
        }
        retired
    }

    pub(super) fn resume_file_watch(&mut self, scope: FileScope) {
        let panel = &mut self.areas.workspace.code;
        let (Some(target), Some(viewer)) = (&panel.target, &mut panel.files.viewer) else {
            return;
        };
        if viewer.document.reads != 0 {
            return;
        }
        if !viewer
            .document
            .resumed_watch
            .as_ref()
            .is_some_and(|watch| watch.scope == scope)
        {
            viewer.watch.reconnect();
            viewer.document.resumed_watch = Some(Resumed {
                scope: scope.clone(),
                verified: false,
                pending: None,
            });
        }
        let Some(state) = viewer.document.resumed_watch.as_mut() else {
            return;
        };
        let Ok(ticket) = panel.tickets.issue() else {
            return;
        };
        let Some(ask) = viewer
            .watch
            .ask(scope.root(), viewer.path.clone(), Instant::now())
        else {
            return;
        };
        let page_limit = if viewer.edit.is_some() {
            u32::try_from(vessel_app_view::workspace::editor::MAX_EDITABLE_BYTES).ok()
        } else {
            None
        };
        let request = FileWatch {
            scope,
            verify_session: (!state.verified).then_some(target.session),
            opening: viewer.document.instance,
            ticket,
            ask,
            page_limit,
        };
        state.pending = Some(request.clone());
        self.command(Command::CodeSource(Request::FileWatch(request)));
    }

    pub(in crate::areas::workspace::code) fn resumed_file_answer(
        &mut self,
        request: &Request,
        result: Result<FileObservation, Problem>,
        cx: &mut Context<'_, Self>,
    ) {
        let Request::FileWatch(request) = request else {
            return;
        };
        if !self.watch_scope_current(&request.scope) {
            return;
        }
        let panel = &mut self.areas.workspace.code;
        if !panel.root().is_some_and(|(machine, root)| {
            machine == request.scope.connection().machine().as_str()
                && *root == request.scope.root()
        }) {
            return;
        }
        let Some(viewer) = panel.files.viewer.as_mut().filter(|viewer| {
            viewer.document.instance == request.opening && viewer.path == request.ask.path
        }) else {
            return;
        };
        let Some(state) = viewer
            .document
            .resumed_watch
            .as_mut()
            .filter(|state| state.pending.as_ref() == Some(request))
        else {
            return;
        };
        state.pending = None;
        if !panel.open || panel.tab != Tab::Files {
            viewer.watch.reconnect();
            return;
        }
        let (observed, page) = match result {
            Ok(answer) => {
                state.verified = true;
                (Ok(answer.observed), answer.page)
            }
            Err(problem) => (Err(problem), None),
        };
        let editor = viewer
            .edit
            .as_ref()
            .and_then(|edit| edit.model.version())
            .and_then(|version| version.hash.as_ref());
        let answered = viewer
            .watch
            .answered(&request.ask, observed, editor, Instant::now());
        let (rest, wait) = match answered {
            Answered::Stale | Answered::Stopped => return,
            Answered::Quiet { rest, wait } | Answered::Changed { rest, wait } => (rest, wait),
        };
        if (matches!(answered, Answered::Changed { .. }) || request.verify_session.is_some())
            && let Some(page) = page
        {
            self.refresh_resumed_file(request, page, cx);
        }
        rest_watch(request.opening, rest, wait, cx);
    }

    fn refresh_resumed_file(
        &mut self,
        request: &FileWatch,
        page: Result<FileRead, Problem>,
        cx: &mut Context<'_, Self>,
    ) {
        let Some(viewer) = self
            .areas
            .workspace
            .code
            .files
            .viewer
            .as_mut()
            .filter(|viewer| viewer.document.reads == 0)
        else {
            return;
        };
        let _revision = viewer.sync_draft(cx);
        if let Some(edit) = &mut viewer.edit {
            let _step = edit.model.reconcile();
        }
        let seen = match &page {
            Ok(page) => page
                .version
                .hash
                .clone()
                .map_or(ReadAnchor::Unknown, ReadAnchor::Hashed),
            Err(problem) if problem.code() == Some(ErrorCode::NotFound) => ReadAnchor::Missing,
            Err(_) => ReadAnchor::Unknown,
        };
        let ask = ReadFile {
            root: request.ask.root,
            path: request.ask.path.clone(),
            offset: 0,
            limit: request.page_limit,
        };
        self.file_read(&ask, page, cx);
        self.code_file_seen(&ask, seen);
    }
}
