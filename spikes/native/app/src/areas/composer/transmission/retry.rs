//! Retry an attachment prompt only after a definite non-send, using the
//! selected session's original node and a live admission for the same alias.
use super::{Arc, Command, Context, DraftKey, Files, Phase, Shell, SubmitFailure, WithFiles};
use vessel_app_kit::ui::{AnyElement, IntoElement as _, StatefulInteractiveElement as _};
use vessel_app_kit::{ButtonKind, ButtonState, Tokens, button_with_kind};
use vessel_app_view::connection::ConnectionContext;

impl Shell {
    fn attachment_retry_admission(&self, captured: &Arc<WithFiles>) -> Option<ConnectionContext> {
        let session = captured.session;
        let Phase::Retained { payload, problem } = &self.areas.composer.sends.get(&session)?.phase
        else {
            return None;
        };
        if !Arc::ptr_eq(payload, captured)
            || !matches!(problem, SubmitFailure::NotSent | SubmitFailure::Target(_))
            || self.composer_destination() != Some(DraftKey::Session { session })
        {
            return None;
        }
        let open = self.areas.session.open.as_ref()?;
        let connection = self.attachment_connection_for_open(&payload.machine, session)?;
        let same_admission = connection == payload.connection;
        if connection.node() != payload.expected_node
            || (same_admission && matches!(problem, SubmitFailure::Target(_)))
        {
            return None;
        }
        // An unbound open can keep its own admission. Rebinding requires a
        // durable destination, since a lookup can be tied to its old lease.
        (same_admission
            || open
                .binding
                .as_ref()
                .is_some_and(|binding| !binding.on_original_connection()))
        .then_some(connection)
    }

    fn retry_attachment_submission(
        &mut self,
        captured: &Arc<WithFiles>,
        cx: &mut Context<'_, Self>,
    ) {
        let Some(connection) = self.attachment_retry_admission(captured) else {
            return;
        };
        let Some(waiting) = self.areas.composer.sends.get_mut(&captured.session) else {
            return;
        };
        // A new Arc distinguishes results from a retired attempt even when
        // their contents match. The link rechecks this admission at dispatch.
        let attempt = Arc::new(WithFiles {
            connection,
            ..(**captured).clone()
        });
        waiting.phase = Phase::Submitting(Arc::clone(&attempt));
        self.command(Command::Files(Files::Prompt(attempt)));
        cx.notify();
    }
}

pub(super) fn button(
    shell: &Shell,
    payload: &Arc<WithFiles>,
    tokens: &Tokens,
    cx: &mut Context<'_, Shell>,
) -> AnyElement {
    let state = if shell.attachment_retry_admission(payload).is_some() {
        ButtonState::Enabled
    } else {
        ButtonState::Disabled
    };
    let button = button_with_kind(
        "attachment-retry-payload",
        shell.words.composer().file_submission_retry(),
        ButtonKind::Primary,
        state,
        tokens,
    );
    #[cfg(test)]
    let button = {
        use vessel_app_kit::ui::InteractiveElement as _;
        button.debug_selector(|| "attachment-retry-payload".to_owned())
    };
    if state == ButtonState::Enabled {
        let payload = Arc::clone(payload);
        return button
            .on_click(cx.listener(move |shell, _event, _window, cx| {
                shell.retry_attachment_submission(&payload, cx);
            }))
            .into_any_element();
    }
    button.into_any_element()
}

#[cfg(test)]
mod tests;
