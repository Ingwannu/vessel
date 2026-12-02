//! The shown file's watch carried out (`view::workspace::watch` decides,
//! ADR 0105): an observation asked while the Files tab shows the file on a
//! machine that has `file.observe`, its answer reading the file again when
//! it changed, and the pause before the next ask.
//!
//! [Decision Log]
//! - Purpose: Paseo's open file follows the disk while its tab is on screen
//!   (`file-panels/file/handle.ts`, `setObserving`).
//! - Constraint: one file is shown at a time here; answers come without a
//!   window and in any order, so each is matched to the observation out.
//! - Choice: ask after the shown file's read answers (never before a read
//!   of it landed), when the panel opens on Files or the tab turns to
//!   Files, and after each pause; a change runs
//!   the same re-read a git write does (`reread_shown_file`). Hidden, the
//!   watch asks nothing more; shown again, its anchor reports what changed
//!   meanwhile (Paseo: "coming back reports what changed meanwhile").
//! - Cost: the link has no cancel: an observation out when the file is
//!   left is ignored, holding a node observer and a wait share until the
//!   node's heartbeat; its answer finds no viewer and is dropped.

use std::time::{Duration, Instant};

use vessel_app_kit::ui::Context;
use vessel_app_link::workspace::{Ask, FileAsk};
use vessel_app_view::workspace::file_panels::offered;
use vessel_app_view::workspace::file_scope::FileScope;
use vessel_app_view::workspace::file_ticket::FileTicket;
use vessel_app_view::workspace::problem::Problem;
use vessel_app_view::workspace::watch::{Answered, ReadAnchor};
use vessel_proto::workspace::ReadFile;
use vessel_proto::workspace::panel_files::{ObserveFile, ObservedFile};

use super::Tab;
use crate::shell::Shell;

mod reconnect;
pub(super) use reconnect::Resumed;

impl Shell {
    /// Ask the shown file's next observation: the panel is out on Files,
    /// its machine has `file.observe`, and the watch has none out.
    pub(in crate::areas::workspace) fn code_watch(&mut self) {
        let panel = &self.areas.workspace.code;
        if !panel.open || panel.tab != Tab::Files {
            return;
        }
        let Some((machine, root)) = panel
            .root()
            .map(|(machine, root)| (machine.to_owned(), *root))
        else {
            return;
        };
        let known = self
            .fleet
            .machines
            .iter()
            .find(|known| known.name == machine);
        if !offered(known.and_then(|known| known.protocol)) {
            return;
        }
        if let Some(original) = panel
            .files
            .viewer
            .as_ref()
            .and_then(|viewer| viewer.document.scope.as_ref())
        {
            let Some(current) = known
                .and_then(vessel_app_view::Machine::connection_context)
                .filter(|current| {
                    current.node() == original.node()
                        && current.machine() == original.connection().machine()
                        && root == original.root()
                })
            else {
                return;
            };
            if &current != original.connection() {
                self.resume_file_watch(FileScope::new(current, root));
                return;
            }
        }
        let Some(viewer) = self.areas.workspace.code.files.viewer.as_mut() else {
            return;
        };
        if let Some(ask) = viewer.watch.ask(root, viewer.path.clone(), Instant::now()) {
            self.ask(&machine, Ask::File(FileAsk::Observe(ask)));
        }
    }

    pub(in crate::areas::workspace) fn file_observed_from(
        &mut self,
        machine: &str,
        ask: &ObserveFile,
        result: Result<ObservedFile, Problem>,
        cx: &mut Context<'_, Self>,
    ) {
        if !self.file_answer_is_ours(machine) {
            return;
        }
        let original = self
            .areas
            .workspace
            .code
            .files
            .viewer
            .as_ref()
            .and_then(|viewer| viewer.document.scope.as_ref());
        if original.is_some_and(|scope| !self.watch_scope_current(scope)) {
            return;
        }
        self.file_observed(ask, result, cx);
    }

    /// A read of `ask` answered with content `seen`: what the panel shows
    /// read-only now; then the watch may ask.
    pub(in crate::areas::workspace) fn code_file_seen(&mut self, ask: &ReadFile, seen: ReadAnchor) {
        let panel = &mut self.areas.workspace.code;
        if panel.root().map(|(_, root)| root) != Some(&ask.root) {
            return;
        }
        if let Some(viewer) = panel
            .files
            .viewer
            .as_mut()
            .filter(|viewer| viewer.path == ask.path)
        {
            viewer.watch.seen(seen);
        }
        self.code_watch();
    }

    /// An observation of the shown file answered.
    pub(in crate::areas::workspace) fn file_observed(
        &mut self,
        ask: &ObserveFile,
        result: Result<ObservedFile, Problem>,
        cx: &mut Context<'_, Self>,
    ) {
        let panel = &mut self.areas.workspace.code;
        if panel.root().map(|(_, root)| root) != Some(&ask.root) {
            return;
        }
        let Some(viewer) = panel
            .files
            .viewer
            .as_mut()
            .filter(|viewer| viewer.path == ask.path)
        else {
            return;
        };
        let editor = viewer
            .edit
            .as_ref()
            .and_then(|edit| edit.model.version())
            .and_then(|version| version.hash.clone());
        let now = Instant::now();
        let opening = viewer.document.instance;
        let answered = viewer.watch.answered(ask, result, editor.as_ref(), now);
        let (rest, wait) = match answered {
            Answered::Stale | Answered::Stopped => return,
            Answered::Quiet { rest, wait } => (rest, wait),
            Answered::Changed { rest, wait } => {
                self.reread_shown_file();
                (rest, wait)
            }
        };
        rest_watch(opening, rest, wait, cx);
    }
}

/// After the pause `rest` of `wait`, the watch of `path` (if still shown)
/// may ask again.
fn rest_watch(opening: FileTicket, rest: u64, wait: Duration, cx: &mut Context<'_, Shell>) {
    cx.spawn(async move |this, cx| {
        cx.background_executor().timer(wait).await;
        let _gone = this.update(cx, |shell, _cx| {
            let viewer = shell.areas.workspace.code.files.viewer.as_mut();
            if let Some(viewer) = viewer.filter(|viewer| viewer.document.instance == opening) {
                viewer.watch.rested(rest);
                shell.code_watch();
            }
        });
    })
    .detach();
}
