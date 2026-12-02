//! Hold the original prompt and tray while an ended session wakes for upload.

use vessel_app_kit::ui::{Context, Window};
use vessel_app_link::{Command, attachments::Files};
use vessel_app_view::composer::drafts::DraftKey;
use vessel_proto::Delivery;

use super::Waiting;
use crate::areas::composer::transmission::Phase;
use crate::shell::Shell;

impl Shell {
    /// Resume an ended conversation before uploading, preserving the pending
    /// text and tray if resuming fails. No plain-text prompt escapes first.
    pub(crate) fn resume_attachment_prompt(
        &mut self,
        message: vessel_proto::timeline::ClientMessageId,
        text: &str,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let Some(open) = self.areas.session.open.as_ref() else {
            return;
        };
        let session = open.session;
        let machine = open.machine.clone();
        let Ok(key) = vessel_app_view::machine_book::Name::parse(&machine) else {
            self.toast(
                self.words.composer().file_wake_failed(),
                vessel_app_view::toasts::ToastTone::Error,
                cx,
            );
            return;
        };
        let Some(connection) = self.attachment_connection_for_open(&key, session) else {
            self.conversation_send_failed();
            self.toast(
                self.words.composer().file_capabilities_failed(),
                vessel_app_view::toasts::ToastTone::Error,
                cx,
            );
            return;
        };
        let expected_node = connection.node();
        let Ok(context) = self.prepare_session_context(session, cx) else {
            return;
        };
        let local_files = self.retained_local_files(DraftKey::Session { session });
        drop(
            self.areas.composer.sends.insert(
                session,
                Waiting {
                    connection: connection.clone(),
                    message: message.clone(),
                    local_files,
                    draft_at: self
                        .areas
                        .composer
                        .drafts
                        .capture(DraftKey::Session { session }, text),
                    workspace: None,
                    phase: Phase::Preparing,
                    context,
                    queued: self.queue_take_blocks(session),
                    machine: key.clone(),
                    expected_node,
                    text: text.to_owned(),
                    delivery: Delivery::Queue,
                    creation: None,
                },
            ),
        );
        self.local_files_changed(cx);
        self.areas.session.resuming = Some(text.to_owned());
        self.areas.session.resume_error = None;
        self.command(Command::Files(Files::Wake(
            vessel_app_link::attachments::Wake {
                connection,
                message,
                machine: key,
                expected_node,
                session,
            },
        )));
        self.session_composer_sent(window, cx);
        cx.notify();
    }
}
