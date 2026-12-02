//! The link task's command dispatch (`State::handle`), moved unchanged out of the crate root.
//!
//! [Decision Log]
//! - Purpose: the link task's command dispatch sits beside the crate root, which then
//!   fits its 500-line budget and leaves the size list, so packages can
//!   register a module and a hub without growing a listed file.
//! - Constraint: the bodies are exactly what they were in `lib.rs`; only
//!   their visibility widens to `pub(super)` so the root actor still calls
//!   them. Order and effects do not change.
//! - Alternatives: raise the root's recorded size (the list only shrinks).
//! - Choice: a child module of the crate root, as `options.rs` is.
//! - Cost: one more file; no API, behaviour or dependency change.

use super::{Command, Event, LinkError, Offer, State, drafts, nodes, pairing};
use vessel_proto::{PermissionOutcome, SessionInput};

const CANCEL_TURN: SessionInput = SessionInput::CancelTurn { turn: None };

impl State {
    pub(super) async fn handle(&mut self, command: Command) {
        match command {
            Command::Usage(ask) => self.usage(ask).await,
            Command::SessionAccess(access) => self.session_access(access),
            Command::Sessions(ask) => self.session_navigation(ask),
            Command::SessionLifecycle(request) => self.session_lifecycle(&request),
            Command::Create(ask) => self.create(ask),
            Command::History(ask) => self.history(ask).await,
            Command::Labels(request) => self.labels(request).await,
            Command::WorkspaceTitle(request) => self.workspace_title(request).await,
            Command::Reload => self.reload().await,
            Command::RetireConnection(tag) => self.closed_connection(&tag).await,
            Command::Agents {
                machine,
                request,
                ask,
            } => {
                let client = self.client(machine.as_str()).ok().cloned();
                self.agents
                    .ask(client, machine, request, ask, self.events.clone())
                    .await;
            }

            Command::Machines(ask) => self.machine_book(ask).await,
            Command::CodeSource(request) => self.code_source(request).await,
            Command::Sync { machine, ticket } => self.sync(&machine, ticket).await,
            Command::Claims(ask) => self.claims(ask).await,
            Command::TerminalClaims(ask) => self.terminal_claims(ask).await,
            Command::ReadInbox(read) => self.read_inbox(&read),
            Command::ClearTerminalAttention { machine, clear } => {
                self.clear_terminal_attention(&machine, clear);
            }
            Command::LocateTerminal(locate) => self.locate_terminal(locate),
            Command::NodeSettings(ask) => self.node_settings(ask).await,
            Command::TerminalProfiles(ask) => self.terminal_profiles(ask).await,
            Command::Diagnostics(ask) => self.diagnostics(ask).await,
            Command::Schedules(request) => self.schedule(request).await,
            Command::ScheduleForm(request) => self.schedule_form(request).await,
            Command::Plugins(ask) => self.plugins(ask, Event::Plugins).await,
            Command::PluginCatalog(ask) => self.plugins(ask, Event::PluginCatalog).await,
            Command::Devices {
                context,
                ticket,
                ask,
            } => self.devices(&context, ticket, ask).await,
            Command::Open { machine, session } => self.open(&machine, session),
            Command::Prompt {
                machine,
                session,
                text,
                delivery,
            } => self.prompt(&machine, session, text, delivery).await,
            Command::Start {
                machine,
                harness,
                folder,
                prompt,
                options,
            } => {
                self.start(&machine, harness, folder, Some(prompt), options)
                    .await;
            }
            Command::Options { machine, harness } => self.options(machine, harness),
            Command::KeepCommands {
                machine,
                harness,
                commands,
            } => self.keep_commands(&machine, harness, commands),
            Command::SaveDrafts(drafts) => drafts::save_ordered(drafts).await,
            Command::Files(files) => self.files(files).await,
            Command::Resume {
                machine,
                session,
                text,
            } => self.resume(&machine, session, text).await,
            Command::Stop { machine, session } => self.input(&machine, session, CANCEL_TURN).await,
            Command::Answer {
                machine,
                session,
                id,
                option,
            } => self.answer_permission(&machine, session, id, option).await,
            Command::Pair {
                offer,
                name,
                prefer_node_name,
            } => self.pair(&offer, &name, prefer_node_name).await,
            Command::Act {
                machine,
                session,
                act,
            } => self.act(&machine, session, act),
            Command::Workspace { machine, ask } => self.workspace(machine, ask),
            Command::Download(download) => self.download_workspace_file(download),
            Command::Search(ask) => self.search(ask),
            Command::Terminals(ask) => self.terminals(ask).await,
            Command::SavePrefs(prefs) => save_prefs(prefs, false).await,
            Command::SaveRememberedPrefs(prefs) => save_prefs(prefs, true).await,
            Command::PreferenceStore(ask) => self.preference_store(ask).await,
        }
    }

    async fn preference_store(&self, ask: crate::preference_store::Ask) {
        use crate::preference_store::{Answer, Problem};

        let ticket = ask.ticket;
        let result = tokio::task::spawn_blocking(move || super::Prefs::store(&ask.action))
            .await
            .unwrap_or(Err(Problem::Write));
        self.emit(Event::PreferenceStore(Answer { ticket, result }))
            .await;
    }

    /// Answer a permission the agent asked for with the option chosen; out
    /// of `handle` so its arms stay within the function budget.
    async fn answer_permission(
        &self,
        machine: &str,
        session: vessel_proto::SessionId,
        id: vessel_proto::PermissionId,
        option: vessel_proto::PermissionOptionId,
    ) {
        let input = SessionInput::AnswerPermission {
            id,
            outcome: PermissionOutcome::Selected { option },
        };
        self.input(machine, session, input).await;
    }

    /// Pair with an offer, then read the book again; out of `handle` so
    /// its arms stay within the function budget (the Decision Log below).
    async fn pair(&mut self, offer: &Offer, name: &str, prefer_node_name: bool) {
        match nodes::pair(offer, name, prefer_node_name).await {
            Ok((node, via, address)) => {
                self.emit(Event::Paired { node, via, address }).await;
                self.reload().await;
            }
            Err(LinkError::BookFault(fault)) => self.emit(Event::BookUnreadable(fault)).await,
            Err(error) => self.emit(Event::PairFailed(pairing::problem(&error))).await,
        }
    }
}

// [Decision Log]
// Keep the command match within its function budget so feature registrations
// remain one-line arms. The same blocking save remains awaited before the
// actor handles its next command; errors and logging remain unchanged.
async fn save_prefs(prefs: Box<super::Prefs>, remembered_only: bool) {
    let saved = tokio::task::spawn_blocking(move || {
        if remembered_only {
            prefs.save_remembered()
        } else {
            prefs.save()
        }
    })
    .await;
    match saved {
        Ok(Ok(())) => {}
        Ok(Err(error)) => tracing::warn!(%error, "could not save the app's choices"),
        Err(error) => tracing::warn!(%error, "could not save the app's choices"),
    }
}
