//! The manager receives connection text only after the operator reviews it.

use std::sync::Arc;

use gpui::{
    Context, EventEmitter, InteractiveElement as _, IntoElement, ParentElement as _, Render,
    StatefulInteractiveElement as _, Styled as _, Task, Window, div, prelude::FluentBuilder as _,
    px,
};
use vessel_app_kit::{
    TextField, Tokens,
    field::{FieldId, SecretEdit, SecretField, SecretFieldContent, SecretInput, SecretPresence},
    flow_sheet::flow_error,
    outline_button,
    theme::spacing,
    tokens,
};
use vessel_app_link::paseo::{
    host_setup::{ConnectionKind, RegistrationIntent, SetupError, register},
    transport::{PaseoConnection, PaseoError, PaseoGeneration},
};

use super::{PageContext, follow};

pub(in crate::paseo) struct RegistrationChanged;

pub(in crate::paseo) struct Registration {
    page: PageContext,
    label: TextField,
    connection: SecretField,
    candidate: Option<SecretInput>,
    review: Option<Arc<RegistrationIntent>>,
    action: Option<Task<()>>,
    status: Status,
    _connection: Task<()>,
}

#[derive(Clone, Copy)]
enum Status {
    Editing,
    Reviewed,
    Saving,
    Acknowledged,
    Failed(SetupError),
    Uncertain,
}

impl EventEmitter<RegistrationChanged> for Registration {}

impl Registration {
    pub(in crate::paseo) fn new(
        page: PageContext,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) -> Self {
        let label = TextField::new(
            "Host label (optional)",
            |_: &mut Self, _, _, _| {},
            window,
            cx,
        );
        label.set_accessible_label("Host label", cx);
        let connection = SecretField::new(
            SecretFieldContent {
                label: "Connection or pairing link".into(),
                empty: "Paste a connection or pairing link".into(),
                set: "Connection entered".into(),
                presence: SecretPresence::Absent,
            },
            Self::on_enter,
            Self::on_edit,
            window,
            cx,
        );
        let connection_task = follow(&page.client, |_, _, cx| cx.notify(), cx);
        Self {
            page,
            label,
            connection,
            candidate: None,
            review: None,
            action: None,
            status: Status::Editing,
            _connection: connection_task,
        }
    }

    fn on_edit(&mut self, id: FieldId, edit: SecretEdit, cx: &mut Context<'_, Self>) {
        if self.connection.id() != id || self.action.is_some() || self.review.is_some() {
            return;
        }
        self.candidate = match edit {
            SecretEdit::Replace(input) => Some(input),
            SecretEdit::Unchanged => None,
        };
        self.status = Status::Editing;
        cx.notify();
    }

    fn on_enter(
        &mut self,
        id: FieldId,
        edit: SecretEdit,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        self.on_edit(id, edit, cx);
        self.review(window, cx);
    }

    fn review(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        if self.action.is_some() || self.review.is_some() {
            return;
        }
        let Some(value) = self.candidate.take() else {
            return;
        };
        match RegistrationIntent::new(value.into_value(), &self.label.text(cx)) {
            Ok(intent) => {
                self.connection.clear(window, cx);
                self.review = Some(Arc::new(intent));
                self.status = Status::Reviewed;
            }
            Err(error) => {
                self.connection.clear(window, cx);
                self.status = Status::Failed(error);
            }
        }
        cx.notify();
    }

    fn generation(&self) -> Option<PaseoGeneration> {
        match &*self.page.client.connection().borrow() {
            PaseoConnection::Connected { generation, .. } => Some(*generation),
            PaseoConnection::Connecting | PaseoConnection::Disconnected { .. } => None,
        }
    }

    fn confirm(&mut self, cx: &mut Context<'_, Self>) {
        if self.action.is_some() {
            return;
        }
        let (Some(generation), Some(intent)) = (self.generation(), self.review.clone()) else {
            return;
        };
        self.status = Status::Saving;
        let client = self.page.client.clone();
        let request = self
            .page
            .runtime
            .spawn(async move { register(&client, generation, &intent).await });
        self.action = Some(cx.spawn(async move |this, cx| {
            let result = request
                .await
                .unwrap_or(Err(PaseoError::OutcomeUnknown.into()))
                .map(drop);
            let _updated = this.update(cx, |this, cx| this.completed(result, cx));
        }));
        cx.notify();
    }

    fn completed(&mut self, result: Result<(), SetupError>, cx: &mut Context<'_, Self>) {
        self.action = None;
        self.status = match result {
            Ok(()) => {
                self.review = None;
                cx.emit(RegistrationChanged);
                Status::Acknowledged
            }
            Err(SetupError::Transport(PaseoError::OutcomeUnknown | PaseoError::RequestTimeout)) => {
                cx.emit(RegistrationChanged);
                Status::Uncertain
            }
            Err(error) => Status::Failed(error),
        };
        cx.notify();
    }

    fn cancel_review(&mut self, cx: &mut Context<'_, Self>) {
        self.review = None;
        self.status = Status::Editing;
        cx.notify();
    }
}

impl Render for Registration {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let tokens = tokens(cx);
        let form = div()
            .flex()
            .flex_col()
            .gap(px(spacing::S2))
            .child("Add a registered host");
        let form = if let Some(intent) = &self.review {
            form.child(self.review_card(intent, &tokens, cx))
        } else {
            form.child(self.fields(&tokens, cx))
        };
        match self.status {
            Status::Editing | Status::Reviewed => form,
            Status::Saving => form.child("Saving registration…"),
            Status::Acknowledged => form.child("Registration saved. The host must authenticate before it can be selected."),
            Status::Failed(error) => form.child(flow_error(error.to_string(), &tokens)),
            Status::Uncertain => form.child(flow_error("The daemon may have saved this registration. Check Hosts, or retry the same registration.", &tokens)),
        }
    }
}

impl Registration {
    fn fields(&self, tokens: &Tokens, cx: &mut Context<'_, Self>) -> gpui::Div {
        let can_review = self.candidate.is_some();
        div()
            .flex()
            .flex_col()
            .gap(px(spacing::S2))
            .child(
                "Enter a loopback address, TLS WebSocket, SSH connection, or Paseo pairing link.",
            )
            .child(self.label.element(tokens, false, cx))
            .child(self.connection.element(tokens, false, cx))
            .child(
                outline_button("paseo-host-review", "Review connection", can_review, tokens)
                    .debug_selector(|| "paseo-host-review".to_owned())
                    .when(can_review, |button| {
                        button.on_click(cx.listener(|this, _, window, cx| this.review(window, cx)))
                    }),
            )
    }

    fn review_card(
        &self,
        intent: &RegistrationIntent,
        tokens: &Tokens,
        cx: &Context<'_, Self>,
    ) -> gpui::Div {
        let can_edit = self.action.is_none();
        let online = self.generation().is_some();
        let can_register = online && can_edit;
        let review = intent.review();
        let note = match review.kind {
            ConnectionKind::Loopback => {
                "The manager will connect to its own loopback and pin the first authenticated daemon ID."
            }
            ConnectionKind::Tls => {
                "The manager verifies TLS and pins the first authenticated daemon ID."
            }
            ConnectionKind::Ssh => {
                "The manager uses its OpenSSH configuration and pins the first authenticated daemon ID."
            }
            ConnectionKind::Relay => {
                "Verify the daemon ID and public-key fingerprint before trusting this pairing link."
            }
        };
        let confirm = if matches!(self.status, Status::Uncertain) {
            "Retry same registration"
        } else {
            "Trust and register"
        };
        div()
            .flex()
            .flex_col()
            .gap(px(spacing::S2))
            .child(review.endpoint.clone())
            .child(note)
            .children(review.relay.as_ref().map(|relay| {
                div()
                    .flex()
                    .flex_col()
                    .child(format!("Daemon ID {}", relay.server_id))
                    .child(format!("Key fingerprint {}", relay.fingerprint))
            }))
            .child(
                outline_button("paseo-host-register", confirm, can_register, tokens)
                    .debug_selector(|| "paseo-host-register".to_owned())
                    .when(can_register, |button| {
                        button.on_click(cx.listener(|this, _, _, cx| this.confirm(cx)))
                    }),
            )
            .child(
                outline_button(
                    "paseo-host-review-cancel",
                    "Discard review",
                    can_edit,
                    tokens,
                )
                .when(can_edit, |button| {
                    button.on_click(cx.listener(|this, _, _, cx| this.cancel_review(cx)))
                }),
            )
    }
}
