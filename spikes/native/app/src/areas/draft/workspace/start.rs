//! Explicit, admitted workspace draft creation. The tab retains its payload until first delivery.

mod target;

use target::{placed_in, workspace_target};

use super::{WorkspaceDraft, WorkspaceDraftAdmission};
use crate::{
    areas::composer::{PrepareProblem, WorkspaceInput},
    shell::Shell,
};
use vessel_app_kit::ui::{Context, Window};
use vessel_app_link::{
    Command,
    attachments::receipts::WorkspacePromptSource,
    creation::{Answer, Ask, FirstInput, Target},
    sessions::Binding,
};
use vessel_app_view::{
    Card,
    composer::drafts::DraftKey,
    creation::{Completion, Failure, Flow, Stage, Ticket, Transition},
    layout::{ClosePlan, DraftId, HostAlias, LayoutKey, WorkspaceDraftRef},
};
use vessel_proto::{HarnessRef, SessionId};

pub(super) struct Attempt {
    host: LayoutKey,
    close: ClosePlan,
    binding: Option<Binding>,
    delivering: bool,
    receipt_source: WorkspacePromptSource,
    draft_at: Option<chrono::DateTime<chrono::Utc>>,
}

pub(super) struct Finished {
    source: DraftKey,
    ticket: Ticket,
}

impl Shell {
    pub(super) fn submit_workspace_draft(
        &mut self,
        workspace: &LayoutKey,
        draft: DraftId,
        text: &str,
        window: &Window,
        cx: &mut Context<'_, Self>,
    ) {
        let Some(admission) = self.workspace_draft_admission(workspace, draft) else {
            return;
        };
        let DraftKey::Workspace {
            node,
            workspace: id,
            ..
        } = admission.target
        else {
            return;
        };
        let reference = WorkspaceDraftRef {
            node,
            workspace: id,
            draft,
        };
        let Some((host, close)) = self.selected_workspace_draft_close(reference, window) else {
            return;
        };
        let Ok(machine) = HostAlias::parse(admission.scope.machine.as_str()) else {
            return;
        };
        let receipt_source = WorkspacePromptSource {
            target: reference,
            machine,
            layout: host.clone(),
            tab: close.tab(),
            root: admission.scope.root,
            revision: admission.revision,
        };
        let draft_at = self.areas.composer.drafts.capture(admission.target, text);
        if text.trim().is_empty()
            && !self.composer_has_files(admission.target)
            && !self.composer_has_context(admission.target)
        {
            return;
        }
        let harness = self.workspace_start_harness(&admission);
        let Some(entry) = self.workspace_draft_mut(admission.target) else {
            return;
        };
        let Some((ticket, target)) = workspace_target(entry, &admission, id, harness) else {
            self.workspace_creation_notice(admission.target, Failure::Unsupported, cx);
            return;
        };
        let message = entry.creation.message(ticket);
        let input = WorkspaceInput {
            target: admission.target,
            ticket,
            message: message.clone(),
            connection: admission.connection.clone(),
            text,
        };
        if let Err(problem) = self.prepare_workspace_draft_input(input) {
            let failure = match problem {
                PrepareProblem::Busy | PrepareProblem::Capacity => Failure::QueueFull,
                PrepareProblem::Machine(_)
                | PrepareProblem::Target(_)
                | PrepareProblem::Context(_) => Failure::Refused(vessel_proto::ErrorCode::Conflict),
            };
            self.workspace_creation_notice(admission.target, failure, cx);
            return;
        }
        let Some(entry) = self.workspace_draft_mut(admission.target) else {
            return;
        };
        let starting = if matches!(target, Target::Registered(_)) {
            entry.creation.flow.retry_input(ticket)
        } else {
            entry.creation.flow.begin(ticket, Stage::Resource)
        };
        if starting != Transition::Applied {
            self.rejected_workspace_draft_files(admission.target, ticket, cx);
            return;
        }
        entry.error = None;
        entry
            .composer
            .set_editability(vessel_app_kit::Editability::ReadOnly, cx);
        entry.attempt = Some(Attempt {
            host,
            close,
            binding: None,
            delivering: false,
            receipt_source,
            draft_at,
        });
        self.command(Command::Create(Ask {
            source: admission.target,
            context: admission.connection,
            ticket,
            message,
            machine: admission.scope.machine,
            expected_node: node,
            target,
            input: FirstInput::Deferred,
        }));
        cx.notify();
    }

    fn workspace_start_harness(&self, admission: &WorkspaceDraftAdmission) -> Option<HarnessRef> {
        let machine =
            self.fleet.machines.iter().find(|machine| {
                machine.connection_context().as_ref() == Some(&admission.connection)
            })?;
        let offered = |agent: &&vessel_app_view::Agent| agent.available();
        machine
            .agents
            .iter()
            .filter(offered)
            .find(|agent| self.prefs.agent.as_ref() == Some(&agent.harness))
            .or_else(|| machine.agents.iter().find(offered))
            .map(|agent| agent.harness.clone())
    }

    /// Attachment callbacks must preserve the captured source until settlement.
    pub(crate) fn workspace_creation_locked(&self, source: DraftKey) -> bool {
        let DraftKey::Workspace {
            node,
            workspace,
            draft,
        } = source
        else {
            return false;
        };
        self.areas
            .draft
            .workspace_drafts
            .entries
            .get(&(LayoutKey::Workspace { node, workspace }, draft))
            .is_some_and(|entry| !entry.creation.flow.may_submit())
    }

    fn workspace_draft_mut(&mut self, source: DraftKey) -> Option<&mut WorkspaceDraft> {
        let DraftKey::Workspace {
            node,
            workspace,
            draft,
        } = source
        else {
            return None;
        };
        self.areas
            .draft
            .workspace_drafts
            .entries
            .get_mut(&(LayoutKey::Workspace { node, workspace }, draft))
    }

    pub(crate) fn workspace_creation_answer(&mut self, answer: Answer, cx: &mut Context<'_, Self>) {
        let source = answer.source();
        match answer {
            Answer::Registered {
                ticket,
                machine,
                node,
                context,
                session,
                binding,
                ..
            } => {
                if self
                    .workspace_reply_current(source, ticket)
                    .is_some_and(|entry| {
                        entry.admission.connection == context
                            && entry.admission.connection.node() == node
                            && entry.admission.scope.machine == machine
                            && binding.host == machine
                            && binding.address.session == session.id
                            && binding.allows_connection(&context)
                            && placed_in(&session, entry.admission.scope.root)
                            && entry
                                .creation
                                .registered
                                .as_ref()
                                .is_none_or(|card| card.session == session.id)
                    })
                {
                    if let Some(entry) = self.workspace_draft_mut(source)
                        && let Some(attempt) = &mut entry.attempt
                    {
                        attempt.binding = Some(*binding);
                        entry.creation.registered =
                            Some(Card::from_session(machine.as_str(), &session));
                    }
                } else {
                    self.workspace_creation_failed(source, ticket, Failure::OutcomeUnknown, cx);
                }
            }
            Answer::Progress { ticket, stage, .. } => {
                if let Some(entry) = self.workspace_draft_mut(source) {
                    let _progress = entry.creation.flow.progress(ticket, stage);
                }
            }
            Answer::Complete(_, ticket) => self.workspace_creation_registered(source, ticket, cx),
            Answer::Failed {
                ticket,
                stage,
                failure,
                ..
            } => {
                if let Some(entry) = self.workspace_draft_mut(source) {
                    let _progress = entry.creation.flow.progress(ticket, stage);
                }
                self.workspace_creation_failed(source, ticket, failure, cx);
            }
        }
    }

    fn workspace_reply_current(&self, source: DraftKey, ticket: Ticket) -> Option<&WorkspaceDraft> {
        let DraftKey::Workspace {
            node,
            workspace,
            draft,
        } = source
        else {
            return None;
        };
        let (entry, _) =
            self.workspace_draft_current(&LayoutKey::Workspace { node, workspace }, draft)?;
        let attempt = entry.attempt.as_ref()?;
        (matches!(entry.creation.flow, Flow::Creating { ticket: current, .. } if ticket == current)
            && self.layout_tab_matches(&attempt.host, attempt.close.tab(), attempt.close.target()))
        .then_some(entry)
    }

    fn workspace_creation_registered(
        &mut self,
        source: DraftKey,
        ticket: Ticket,
        cx: &mut Context<'_, Self>,
    ) {
        let receipt = self
            .workspace_reply_current(source, ticket)
            .and_then(|entry| {
                let binding = entry.attempt.as_ref()?.binding.as_ref()?;
                binding
                    .allows_connection(&entry.admission.connection)
                    .then_some(entry.creation.registered.as_ref()?)
            })
            .cloned();
        let Some(card) = receipt else {
            self.workspace_creation_failed(source, ticket, Failure::OutcomeUnknown, cx);
            return;
        };
        let Some(entry) = self.workspace_draft_mut(source) else {
            return;
        };
        let Some(attempt) = &mut entry.attempt else {
            return;
        };
        if attempt.delivering {
            return;
        }
        attempt.delivering = true;
        let _progress = entry.creation.flow.progress(ticket, Stage::InitialInput);
        if !self.started_workspace_draft_files(source, ticket, &card, cx) {
            self.workspace_creation_failed(source, ticket, Failure::QueueFull, cx);
        }
    }

    fn workspace_creation_failed(
        &mut self,
        source: DraftKey,
        ticket: Ticket,
        failure: Failure,
        cx: &mut Context<'_, Self>,
    ) {
        let Some(entry) = self.workspace_draft_mut(source) else {
            return;
        };
        if entry.creation.flow.fail(ticket, failure) != Transition::Applied {
            return;
        }
        entry.attempt = None;
        self.rejected_workspace_draft_files(source, ticket, cx);
        self.workspace_creation_notice(source, failure, cx);
    }

    fn workspace_creation_notice(
        &mut self,
        source: DraftKey,
        failure: Failure,
        cx: &mut Context<'_, Self>,
    ) {
        let words = self.words.creation();
        let why = match failure {
            Failure::QueueFull => words.queue_full(),
            Failure::Unsupported => words.unsupported(),
            Failure::Offline => words.offline(),
            Failure::Refused(_) => words.refused(),
            Failure::OutcomeUnknown => words.outcome_unknown(),
        };
        if let Some(entry) = self.workspace_draft_mut(source) {
            entry.error = Some(why.to_owned());
            cx.notify();
        }
    }

    /// Only an active, registered workspace draft can own this first delivery.
    pub(crate) fn workspace_creation_source(
        &self,
        session: SessionId,
        ticket: Ticket,
        connection: &vessel_app_view::connection::ConnectionContext,
    ) -> Option<DraftKey> {
        self.areas
            .draft
            .workspace_drafts
            .entries
            .values()
            .find_map(|entry| {
                let active = matches!(entry.creation.flow, Flow::Creating {
                ticket: current, stage: Stage::InitialInput, ..
            } if current == ticket);
                (active
                    && entry.admission.connection == *connection
                    && entry
                        .attempt
                        .as_ref()
                        .is_some_and(|attempt| attempt.delivering)
                    && entry
                        .creation
                        .registered
                        .as_ref()
                        .is_some_and(|card| card.session == session))
                .then_some(entry.admission.target)
            })
    }

    /// Recheck placement, retained tab and original actor before uploading or settling.
    pub(crate) fn workspace_delivery_current(&self, source: DraftKey, ticket: Ticket) -> bool {
        self.workspace_reply_current(source, ticket)
            .is_some_and(|entry| {
                entry
                    .attempt
                    .as_ref()
                    .and_then(|attempt| attempt.binding.as_ref())
                    .is_some_and(|binding| binding.allows_connection(&entry.admission.connection))
            })
    }

    /// The first prompt inherits only the source captured by the explicit Send.
    pub(crate) fn workspace_prompt_source(
        &self,
        source: DraftKey,
        ticket: Ticket,
    ) -> Option<(WorkspacePromptSource, Option<chrono::DateTime<chrono::Utc>>)> {
        let attempt = self
            .workspace_reply_current(source, ticket)?
            .attempt
            .as_ref()?;
        (attempt.delivering && attempt.binding.is_some())
            .then(|| (attempt.receipt_source.clone(), attempt.draft_at))
    }

    /// The attachment owner calls only for the immutable prompt that it submitted.
    pub(crate) fn workspace_creation_delivered(
        &mut self,
        source: DraftKey,
        ticket: Ticket,
        result: Result<(), Failure>,
        cx: &mut Context<'_, Self>,
    ) {
        if !self.workspace_delivery_current(source, ticket) {
            self.workspace_creation_failed(source, ticket, Failure::OutcomeUnknown, cx);
            return;
        }
        if let Err(failure) = result {
            self.workspace_creation_failed(source, ticket, failure, cx);
            return;
        }
        self.areas
            .draft
            .workspace_drafts
            .finished
            .push(Finished { source, ticket });
        cx.notify();
    }

    /// Close the exact finished tab and open its real chat only while still selected.
    pub(crate) fn settle_workspace_creations(
        &mut self,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let finished = std::mem::take(&mut self.areas.draft.workspace_drafts.finished);
        for Finished { source, ticket } in finished {
            if !self.workspace_delivery_current(source, ticket) {
                self.workspace_creation_failed(source, ticket, Failure::OutcomeUnknown, cx);
                continue;
            }
            let Some(entry) = self.workspace_draft_mut(source) else {
                continue;
            };
            if entry.creation.flow.complete(ticket) == Completion::Ignored {
                continue;
            }
            let (Some(attempt), Some(card)) =
                (entry.attempt.take(), entry.creation.registered.take())
            else {
                continue;
            };
            let selected = self
                .layout_selected_tab(&attempt.host, window)
                .is_some_and(|(tab, _)| tab == attempt.close.tab());
            self.layout_close_settled(&attempt.host, &attempt.close, Ok(()), cx);
            if selected && !self.layout_tab_exists(&attempt.host, attempt.close.tab()) {
                let mut open = crate::areas::session::Open::of(&card);
                open.binding = attempt.binding;
                self.open_session(open, window, cx);
            }
            self.reload();
        }
    }
}
