//! The pending owner retains the final payload until its exact result arrives.
//! An unknown legacy RPC outcome stays locked; it cannot reupload or resend.
use crate::shell::Shell;
use std::sync::Arc;
use vessel_app_kit::ui::{Context, Window};
use vessel_app_link::{
    Command,
    attachments::{Attach, Files, SubmitFailure, WithFiles},
};
use vessel_app_view::composer::{
    context::{ContextAttachment, Submission, SubmissionOutcome},
    drafts::{DraftKey, Drafts},
    recall::Recall,
    tray::Readiness,
};
use vessel_proto::{Delivered, SessionId};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Phase {
    Preparing,
    ResumeUncertain,
    Submitting(Arc<WithFiles>),
    Retained {
        payload: Arc<WithFiles>,
        problem: SubmitFailure,
    },
}

impl Phase {
    fn unsent_payload(&self) -> Option<&Arc<WithFiles>> {
        let Self::Retained {
            payload,
            problem: SubmitFailure::NotSent | SubmitFailure::Target(_),
        } = self
        else {
            return None;
        };
        Some(payload)
    }
}

impl Shell {
    pub(crate) fn composer_pump(&mut self, session: SessionId, cx: &mut Context<'_, Self>) {
        if let Some(waiting) = self.areas.composer.sends.get(&session)
            && let Some(ticket) = waiting.creation
            && let Some(source) =
                self.workspace_creation_source(session, ticket, &waiting.connection)
            && !self.workspace_delivery_current(source, ticket)
        {
            let _settled = self.settle_workspace_input(
                session,
                Err(vessel_app_view::creation::Failure::OutcomeUnknown),
                cx,
            );
            return;
        }
        let composer = &mut self.areas.composer;
        if composer.capabilities.blocked(session) {
            cx.notify();
            return;
        }
        let Some(waiting) = composer.sends.get(&session).cloned() else {
            cx.notify();
            return;
        };
        if waiting.phase != Phase::Preparing {
            return;
        }
        // Context-only input needs no persistent byte slot and must not evict
        // another composer's retained files just to observe an empty tray.
        let mut empty = vessel_app_view::composer::tray::Tray::default();
        let tray = composer
            .trays
            .get_mut(DraftKey::Session { session })
            .unwrap_or(&mut empty);
        tray.send();
        let mut commands: Vec<Command> = tray
            .starts()
            .into_iter()
            .map(|(item, resume)| {
                Command::Files(Files::Send(Attach {
                    connection: waiting.connection.clone(),
                    message: waiting.message.clone(),
                    machine: waiting.machine.clone(),
                    expected_node: waiting.expected_node,
                    session,
                    key: item.key,
                    name: item.name,
                    mime: item.mime,
                    size: item.size,
                    origin: item.origin,
                    resume,
                }))
            })
            .collect();
        if let Readiness::Ready(attachments) = tray.readiness() {
            super::sent::seed(&composer.sent, &waiting.connection, session, tray);
            let recovery =
                composer
                    .local
                    .production
                    .then(|| vessel_app_link::attachments::PromptRecovery {
                        draft_at: waiting.draft_at,
                        workspace: waiting.workspace,
                        files: waiting
                            .local_files
                            .iter()
                            .map(|file| file.record.clone())
                            .collect(),
                    });
            let prompt = Arc::new(WithFiles {
                connection: waiting.connection,
                message: waiting.message,
                machine: waiting.machine,
                expected_node: waiting.expected_node,
                session,
                text: waiting.text,
                context: waiting.context,
                queued: waiting.queued,
                attachments,
                delivery: waiting.delivery,
                recovery,
            });
            if let Some(waiting) = composer.sends.get_mut(&session) {
                waiting.phase = Phase::Submitting(Arc::clone(&prompt));
            }
            commands.push(Command::Files(Files::Prompt(prompt)));
        }
        for command in commands {
            self.command(command);
        }
        cx.notify();
    }

    pub(super) fn composer_submitted(
        &mut self,
        prompt: Arc<WithFiles>,
        result: Result<Delivered, SubmitFailure>,
        cx: &mut Context<'_, Self>,
    ) {
        if self.review_feedback_answered(&prompt, &result, cx) {
            return;
        }
        let session = prompt.session;
        let Some(waiting) = self.areas.composer.sends.get(&session) else {
            return;
        };
        if !matches!(&waiting.phase, Phase::Submitting(current) if Arc::ptr_eq(current, &prompt)) {
            return;
        }
        if self.settle_workspace_input(
            session,
            result.as_ref().map(|_| ()).map_err(workspace_refusal),
            cx,
        ) {
            return;
        }
        match result {
            Ok(_delivered) => {
                // Paseo's `clearSentAttachments`: a review sent from the
                // composer clears its key's comments.
                let reviews: Vec<_> = prompt
                    .context
                    .iter()
                    .flat_map(Submission::attachments)
                    .filter_map(|item| match item {
                        ContextAttachment::Review(offer) => Some(offer.key.clone()),
                        ContextAttachment::WorkspaceFile(_)
                        | ContextAttachment::Snapshot { .. } => None,
                    })
                    .collect();
                if let Some(context) = &prompt.context
                    && let Some(tray) = self
                        .areas
                        .composer
                        .contexts
                        .get_mut(DraftKey::Session { session })
                {
                    let _settled = tray.settle(context, SubmissionOutcome::Sent);
                }
                if let Some(tray) = self
                    .areas
                    .composer
                    .trays
                    .get_mut(DraftKey::Session { session })
                {
                    tray.clear();
                }
                drop(self.areas.composer.sends.remove(&session));
                self.finish_queue_take_send(session, &prompt.queued);
                if !reviews.is_empty() {
                    for key in &reviews {
                        self.areas.composer.drafts.reviews_mut().clear(key);
                    }
                    self.drafts_changed(cx);
                    self.review_offer_sync();
                }
            }
            Err(problem) => {
                if let Some(waiting) = self.areas.composer.sends.get_mut(&session) {
                    waiting.phase = Phase::Retained {
                        payload: prompt,
                        problem,
                    };
                }
                self.toast(
                    self.words.composer().file_submission_retained(),
                    vessel_app_view::toasts::ToastTone::Error,
                    cx,
                );
            }
        }
        self.local_files_changed(cx);
        cx.notify();
    }
}

// Keep uncertain prompt outcomes locked. A definite refusal can retry the
// first input on the already registered session, without another create.
fn workspace_refusal(problem: &SubmitFailure) -> vessel_app_view::creation::Failure {
    use vessel_app_view::creation::Failure;
    match problem {
        SubmitFailure::NotSent => Failure::QueueFull,
        SubmitFailure::Target(_) => Failure::Refused(vessel_proto::ErrorCode::Conflict),
        SubmitFailure::TimedOut | SubmitFailure::ReceiptUnconfirmed => Failure::OutcomeUnknown,
        #[cfg(not(target_arch = "wasm32"))]
        SubmitFailure::Uncertain(why) => {
            use vessel_app_link::attachments::RequestProblem;
            use vessel_proto::ErrorCode;
            match why {
                RequestProblem::Refused(
                    code @ (ErrorCode::InvalidRequest
                    | ErrorCode::Unauthorized
                    | ErrorCode::Forbidden
                    | ErrorCode::ProtocolMismatch
                    | ErrorCode::NotFound
                    | ErrorCode::Conflict
                    | ErrorCode::Unsupported
                    | ErrorCode::HarnessNotInstalled),
                ) => Failure::Refused(*code),
                RequestProblem::Unsupported => Failure::Unsupported,
                RequestProblem::Exhausted => Failure::QueueFull,
                RequestProblem::Refused(
                    ErrorCode::Internal | ErrorCode::Unavailable | ErrorCode::SpawnFailed,
                )
                | RequestProblem::Retired(_)
                | RequestProblem::InvalidReply
                | RequestProblem::Closed => Failure::OutcomeUnknown,
            }
        }
    }
}

mod retry;
#[cfg(test)]
mod tests;
mod upload_recovery;

impl Shell {
    fn attachment_payload_is_editable(&self, payload: &WithFiles) -> bool {
        let key = DraftKey::Session {
            session: payload.session,
        };
        self.composer_destination() == Some(key)
            && self.areas.session.open.as_ref().is_some_and(|open| {
                open.machine == payload.machine.as_str()
                    && open.binding.as_ref().is_some_and(|binding| {
                        binding.host == payload.machine
                            && binding.address.node == payload.expected_node
                            && binding.address.session == payload.session
                    })
            })
            && (payload.attachments.is_empty()
                || self.areas.composer.trays.get(key).is_some_and(|tray| {
                    matches!(tray.readiness(), Readiness::Ready(files) if files == payload.attachments)
                }))
    }

    fn edit_unsent_attachment(
        &mut self,
        payload: &Arc<WithFiles>,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let session = payload.session;
        if !self
            .areas
            .composer
            .sends
            .get(&session)
            .and_then(|waiting| waiting.phase.unsent_payload())
            .is_some_and(|current| Arc::ptr_eq(current, payload))
            || !self.attachment_payload_is_editable(payload)
        {
            return;
        }
        let prior = self
            .areas
            .session
            .restore
            .borrow()
            .clone()
            .unwrap_or_else(|| {
                let shown = self.areas.session.composer.text(cx);
                if self.areas.composer.recall.showing(&shown) {
                    self.queue_session_draft(session).to_owned()
                } else {
                    shown
                }
            });
        let text = if payload.text.is_empty() {
            prior
        } else if prior.is_empty() {
            payload.text.clone()
        } else {
            format!("{}\n\n{prior}", payload.text)
        };
        if text.len() > Drafts::MAX_TEXT {
            self.toast(
                self.words.composer().file_submission_edit_too_long(),
                vessel_app_view::toasts::ToastTone::Error,
                cx,
            );
            return;
        }
        if let Some(context) = &payload.context
            && !self
                .areas
                .composer
                .contexts
                .get_mut(DraftKey::Session { session })
                .is_some_and(|tray| tray.settle(context, SubmissionOutcome::Failed))
        {
            return;
        }
        // Release the immutable send only after its text and attachments can
        // move together into the selected editor.
        drop(self.areas.composer.sends.remove(&session));
        self.conversation_send_failed();
        drop(self.areas.session.restore.borrow_mut().take());
        self.areas.composer.recall = Recall::default();
        self.keep_queue_session_draft(session, &text, cx);
        self.areas.session.composer.set_text(&text, window, cx);
        self.areas.session.composer.focus(window, cx);
        self.local_files_changed(cx);
        cx.notify();
    }
}

pub(super) fn notice(
    shell: &Shell,
    target: DraftKey,
    tokens: &vessel_app_kit::Tokens,
    cx: &mut Context<'_, Shell>,
) -> Option<vessel_app_kit::ui::AnyElement> {
    use vessel_app_kit::alert::{Content, Size, Variant, alert};
    use vessel_app_kit::theme::spacing;
    use vessel_app_kit::ui::{
        IntoElement as _, ParentElement as _, StatefulInteractiveElement as _, Styled as _, div, px,
    };
    let DraftKey::Session { session } = target else {
        return None;
    };
    let waiting = shell.areas.composer.sends.get(&session)?;
    let words = shell.words.composer();
    let (description, variant) = match &waiting.phase {
        Phase::Preparing if upload_recovery::blocked(shell, session) => {
            (words.file_submission_upload_blocked(), Variant::Error)
        }
        Phase::Preparing => (words.file_submission_preparing(), Variant::Info),
        Phase::Submitting(_) => (words.file_submission_sending(), Variant::Info),
        Phase::ResumeUncertain => (words.file_submission_retained(), Variant::Error),
        Phase::Retained { problem, .. } => match problem {
            SubmitFailure::NotSent | SubmitFailure::Target(_) => {
                (words.file_submission_not_sent(), Variant::Error)
            }
            SubmitFailure::TimedOut | SubmitFailure::ReceiptUnconfirmed => {
                (words.file_submission_retained(), Variant::Error)
            }
            #[cfg(not(target_arch = "wasm32"))]
            SubmitFailure::Uncertain(_) => (words.file_submission_retained(), Variant::Error),
        },
    };
    let action = waiting
        .phase
        .unsent_payload()
        .map(|payload| {
            let retry = retry::button(shell, payload, tokens, cx);
            let edit = shell.attachment_payload_is_editable(payload).then(|| {
                let payload = Arc::clone(payload);
                let button = vessel_app_kit::button(
                    "attachment-edit-draft",
                    words.file_submission_edit_draft(),
                    false,
                    tokens,
                )
                .on_click(cx.listener(move |shell, _event, window, cx| {
                    shell.edit_unsent_attachment(&payload, window, cx);
                }));
                #[cfg(test)]
                let button = {
                    use vessel_app_kit::ui::InteractiveElement as _;
                    button.debug_selector(|| "attachment-edit-draft".to_owned())
                };
                button
            });
            div()
                .flex()
                .flex_wrap()
                .gap(px(spacing::S2))
                .child(retry)
                .children(edit)
                .into_any_element()
        })
        .or_else(|| upload_recovery::edit_button(shell, session, tokens, cx));
    Some(
        alert(
            Content {
                title: None,
                description: Some(div().child(description.to_owned()).into_any_element()),
                action,
            },
            variant,
            Size::Small,
            tokens,
        )
        .into_any_element(),
    )
}
