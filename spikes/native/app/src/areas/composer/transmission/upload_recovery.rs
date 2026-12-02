//! Return a refused upload to its editable draft before a prompt exists.
use super::{Context, DraftKey, Phase, SessionId, Shell, Submission, SubmissionOutcome};
use crate::areas::composer::attach::Waiting;
#[cfg(test)]
use vessel_app_kit::ui::InteractiveElement as _;
use vessel_app_kit::{
    Tokens, button,
    ui::{AnyElement, IntoElement as _, StatefulInteractiveElement as _, Window},
};
use vessel_app_view::composer::{
    drafts::Drafts,
    recall::Recall,
    tray::{ItemState, Tray},
};
use vessel_proto::timeline::ClientMessageId;

pub(super) fn blocked(shell: &Shell, session: SessionId) -> bool {
    shell
        .areas
        .composer
        .trays
        .get(DraftKey::Session { session })
        .is_some_and(is_blocked)
}

fn is_blocked(tray: &Tray) -> bool {
    tray.items()
        .iter()
        .any(|item| matches!(item.state, ItemState::Refused(_) | ItemState::Failed { .. }))
}

impl Shell {
    fn upload_editor_matches(&self, session: SessionId, waiting: &Waiting) -> bool {
        self.composer_destination() == Some(DraftKey::Session { session })
            && self.areas.session.open.as_ref().is_some_and(|open| {
                open.machine == waiting.machine.as_str()
                    && open.binding.as_ref().is_some_and(|binding| {
                        binding.host == waiting.machine
                            && binding.address.node == waiting.expected_node
                            && binding.address.session == session
                    })
            })
    }

    /// Renew only preparation for the same selected session. Once a prompt
    /// might have been dispatched, its outcome owns recovery instead.
    pub(in crate::areas::composer) fn admit_upload_retry(&mut self, session: SessionId) -> bool {
        let key = DraftKey::Session { session };
        if self.composer_destination() != Some(key) {
            return false;
        }
        let Some(waiting) = self.areas.composer.sends.get(&session) else {
            return true;
        };
        if waiting.phase != Phase::Preparing {
            return false;
        }
        let Some(connection) = self.attachment_connection_for_open(&waiting.machine, session)
        else {
            return false;
        };
        if connection == waiting.connection {
            return true;
        }
        if connection.node() != waiting.expected_node
            || waiting.creation.is_some()
            || !self.upload_editor_matches(session, waiting)
            || self.areas.composer.trays.get(key).is_some_and(|tray| {
                tray.items()
                    .iter()
                    .any(|item| matches!(item.state, ItemState::Uploading(_)))
            })
        {
            return false;
        }
        let Some(waiting) = self.areas.composer.sends.get_mut(&session) else {
            return false;
        };
        // A retired worker's result must not settle the new upload of the
        // same file. No prompt has used this attempt's identifier yet.
        waiting.message = ClientMessageId::random();
        waiting.connection = connection;
        true
    }

    fn blocked_upload_to_edit(&self, session: SessionId) -> Option<&Waiting> {
        let waiting = self.areas.composer.sends.get(&session)?;
        let tray = self
            .areas
            .composer
            .trays
            .get(DraftKey::Session { session })?;
        (waiting.phase == Phase::Preparing
            && waiting.creation.is_none()
            && self.upload_editor_matches(session, waiting)
            && is_blocked(tray)
            && !tray
                .items()
                .iter()
                .any(|item| matches!(item.state, ItemState::Waiting(_) | ItemState::Uploading(_))))
        .then_some(waiting)
    }

    fn edit_blocked_upload(
        &mut self,
        session: SessionId,
        message: &ClientMessageId,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let Some(waiting) = self
            .blocked_upload_to_edit(session)
            .filter(|waiting| &waiting.message == message)
        else {
            return;
        };
        // Once the workers have settled the tray can be reused in place.
        // No upload rollback or RPC retry is needed to unlock the editor.
        let text = waiting.text.clone();
        let context = waiting.context.clone();
        self.restore_unsent_attachment_editor(session, &text, context.as_ref(), window, cx);
    }

    fn restore_unsent_attachment_editor(
        &mut self,
        session: SessionId,
        unsent: &str,
        context: Option<&Submission>,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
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
        let text = if unsent.is_empty() {
            prior
        } else if prior.is_empty() {
            unsent.to_owned()
        } else {
            format!("{unsent}\n\n{prior}")
        };
        if text.len() > Drafts::MAX_TEXT {
            self.toast(
                self.words.composer().file_submission_edit_too_long(),
                vessel_app_view::toasts::ToastTone::Error,
                cx,
            );
            return;
        }
        if let Some(context) = context
            && !self
                .areas
                .composer
                .contexts
                .get_mut(DraftKey::Session { session })
                .is_some_and(|tray| tray.settle(context, SubmissionOutcome::Failed))
        {
            return;
        }
        // Release the pending send only after its text and attachments can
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

pub(super) fn edit_button(
    shell: &Shell,
    session: SessionId,
    tokens: &Tokens,
    cx: &mut Context<'_, Shell>,
) -> Option<AnyElement> {
    let waiting = shell.blocked_upload_to_edit(session)?;
    let message = waiting.message.clone();
    let action = button(
        "attachment-edit-before-prompt",
        shell.words.composer().file_submission_edit_draft(),
        false,
        tokens,
    )
    .on_click(cx.listener(move |shell, _event, window, cx| {
        shell.edit_blocked_upload(session, &message, window, cx);
    }));
    #[cfg(test)]
    let action = action.debug_selector(|| "attachment-edit-before-prompt".to_owned());
    Some(action.into_any_element())
}
