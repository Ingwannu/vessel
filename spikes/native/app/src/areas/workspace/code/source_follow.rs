//! Existing root-follow behavior, with original acquisition correlation.
use super::{Ask, Place, Problem, SessionId, Shell, Stale, Summary, Target};
use vessel_app_view::connection::ConnectionContext;
use vessel_app_view::workspace::root::session_root;
use vessel_proto::SessionInfo;
use vessel_proto::workspace::WorkspaceRoot;
impl Shell {
    /// Reuse the Explorer's authenticated session root before the composer
    /// has run its own lookup for an @ mention.
    pub(crate) fn code_composer_root(
        &self,
        session: SessionId,
        connection: &ConnectionContext,
    ) -> Option<WorkspaceRoot> {
        let panel = &self.areas.workspace.code;
        let receipt = panel.target.as_ref()?.receipt.as_ref()?;
        if receipt.session != session || &receipt.context != connection || !receipt.current() {
            return None;
        }
        panel.root().map(|(_, root)| *root)
    }

    /// Follow the open session: read where it runs when it is not the one
    /// shown (the panel open only).
    pub(crate) fn code_follow(&mut self) {
        if !self.areas.workspace.code.open {
            return;
        }
        let Some((machine, session)) = self.code_session() else {
            return;
        };
        let context = self
            .fleet
            .machines
            .iter()
            .find(|item| item.name == machine)
            .and_then(vessel_app_view::Machine::connection_context);
        let same = self
            .areas
            .workspace
            .code
            .target
            .as_ref()
            .is_some_and(|target| {
                target.machine == machine
                    && target.session == session
                    && target.receipt.as_ref().map(|receipt| &receipt.context) == context.as_ref()
            });
        if same {
            return;
        }
        self.dismiss_editor_chooser();
        // This readonly producer cannot cause an alias-only legacy flush or
        // discard an editor while C5's retained-file cutover is still pending.
        if self.areas.workspace.code.files.viewer.is_some() {
            self.areas.workspace.code.changes.sources.invalidate();
            return;
        }
        let panel = &mut self.areas.workspace.code;
        panel.target = Some(Target {
            machine: machine.clone(),
            session,
            place: Place::Reading,
            cwd: None,
            receipt: None,
        });
        // A new session is read whole: nothing it shows is stale.
        panel.stale = Stale::default();
        panel.changes.sources.invalidate();
        panel.changes.close_changes_menus();
        if matches!(panel.changes.scope, super::DiffScope::Commit { .. }) {
            panel.changes.scope = super::DiffScope::Uncommitted;
        }
        panel.changes.summary = Summary::Loading;
        panel.changes.states.clear();
        panel.changes.closed.clear();
        panel.changes.relist();
        panel.files.listings.clear();
        panel.files.actions.root_retry = None;
        panel.files.facts.clear();
        panel.files.refused.clear();
        panel.files.open.clear();
        panel.files.viewer = None;
        panel.files.relist();
        if !self.source_root(&machine, session) {
            self.ask(&machine, Ask::Session(session));
        }
    }

    /// Where a session runs arrived.
    pub(in crate::areas::workspace) fn code_session_read(
        &mut self,
        session: SessionId,
        result: Result<Box<SessionInfo>, Problem>,
    ) {
        self.finder_session_read(session, &result);
        if self
            .areas
            .workspace
            .code
            .target
            .as_ref()
            .is_some_and(|target| target.receipt.is_some())
        {
            return;
        }
        let words = self.words();
        let panel = &mut self.areas.workspace.code;
        let Some(target) = panel
            .target
            .as_mut()
            .filter(|target| target.session == session)
        else {
            return;
        };
        target.place = match &result {
            Ok(info) => session_root(info).map_or(Place::Outside, Place::Root),
            Err(problem) => Place::Failed(words.problem(problem)),
        };
        target.cwd = result.ok().and_then(|info| info.spec.cwd);
        self.code_read_tab();
    }
}
