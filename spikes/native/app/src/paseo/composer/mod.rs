//! The GPUI editor and retained send state for one daemon-qualified agent.

mod attachments;
mod draw;
mod interaction;
mod presentation;

use std::sync::Arc;

use gpui::{Context, Window};
use tokio::runtime::Handle;
use vessel_app_kit::field::{Editability, TextField};
use vessel_app_link::paseo::{
    composer::{AgentId, Attachment, Message, Receipt, SendError},
    transport::{PaseoClient, PaseoConnection, PaseoGeneration},
};

/// The timeline's latest activity for the original agent and connection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum AgentActivity {
    /// Await a fresh agent snapshot after load, detach or connection loss.
    Unknown,
    /// The agent can accept the next waiting human prompt.
    Ready,
    /// A turn is active. Send will queue locally until fresh ready state.
    Running,
}

enum Phase {
    Draft,
    Queued,
    Sending,
    Retry(Arc<Message>),
}

enum Notice {
    Sent,
    DaemonQueued,
    MayHaveSent(SendError),
    Problem(String),
}

/// Retain this entity across switches using the original server and agent IDs.
pub(super) struct Composer {
    client: PaseoClient,
    agent_id: AgentId,
    runtime: Handle,
    field: TextField,
    placeholder: String,
    activity: AgentActivity,
    generation: Option<PaseoGeneration>,
    phase: Phase,
    notice: Option<Notice>,
    attachments: Vec<Attachment>,
    picking: bool,
    controls: interaction::Controls,
}

impl Composer {
    /// Create the native editor and immutable outbound target for this agent.
    pub(super) fn new(
        client: PaseoClient,
        agent_id: AgentId,
        runtime: Handle,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) -> Self {
        cx.observe_global::<crate::paseo::settings::local_preferences::LocalPreferences>(
            |_, cx| {
                cx.notify();
            },
        )
        .detach();
        let presentation = presentation::read(window, cx);
        let field = TextField::composer(&presentation.placeholder, Self::submit, window, cx);
        field.on_edit(Self::edited, window, cx);
        Self {
            client,
            agent_id,
            runtime,
            field,
            placeholder: presentation.placeholder,
            activity: AgentActivity::Unknown,
            generation: None,
            phase: Phase::Draft,
            notice: None,
            attachments: Vec::new(),
            picking: false,
            controls: interaction::Controls::default(),
        }
    }

    /// Feed current timeline state for this target, including unknown during
    /// reconnect. A ready edge drains only this entity's waiting prompt.
    pub(super) fn set_activity_on(
        &mut self,
        activity: AgentActivity,
        generation: Option<PaseoGeneration>,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        if generation.is_some() && generation != self.current_generation() {
            return;
        }
        self.generation = generation;
        self.activity = activity;
        if let Some(generation) = self.admitted_generation()
            && activity == AgentActivity::Ready
            && matches!(self.phase, Phase::Queued)
        {
            self.prepare(
                self.field.text(cx).trim().to_owned(),
                generation,
                window,
                cx,
            );
        }
        cx.notify();
    }

    fn current_generation(&self) -> Option<PaseoGeneration> {
        match &*self.client.connection().borrow() {
            PaseoConnection::Connected { generation, .. } => Some(*generation),
            PaseoConnection::Connecting | PaseoConnection::Disconnected { .. } => None,
        }
    }

    fn admitted_generation(&self) -> Option<PaseoGeneration> {
        self.generation.filter(|generation| {
            self.activity != AgentActivity::Unknown
                && self.current_generation() == Some(*generation)
        })
    }

    fn editable(&self) -> bool {
        matches!(self.phase, Phase::Draft) && !self.picking
    }

    fn edited(&mut self, _window: &mut Window, cx: &mut Context<'_, Self>) {
        if matches!(self.notice, Some(Notice::Sent | Notice::DaemonQueued)) {
            self.notice = None;
        }
        cx.notify();
    }

    fn submit(&mut self, text: String, window: &mut Window, cx: &mut Context<'_, Self>) {
        let trimmed = text.trim();
        if !self.editable() || (trimmed.is_empty() && self.attachments.is_empty()) {
            return;
        }
        let Some(generation) = self.admitted_generation() else {
            return;
        };
        self.notice = None;
        self.field.set_editability(Editability::ReadOnly, cx);
        match self.activity {
            AgentActivity::Running => {
                self.phase = Phase::Queued;
                cx.notify();
            }
            AgentActivity::Ready => {
                let prompt = if trimmed.len() == text.len() {
                    text
                } else {
                    trimmed.to_owned()
                };
                self.prepare(prompt, generation, window, cx);
            }
            AgentActivity::Unknown => {}
        }
    }

    fn prepare(
        &mut self,
        text: String,
        generation: PaseoGeneration,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        self.phase = Phase::Sending;
        cx.notify();
        let client = self.client.clone();
        let agent_id = self.agent_id.clone();
        let files = self.attachments.clone();
        let preparing = self.runtime.spawn(async move {
            Message::prepare(&client, generation, agent_id, text, &files).await
        });
        cx.spawn_in(window, async move |this, cx| {
            let prepared = preparing.await;
            let _closed = this.update_in(cx, |composer, window, cx| match prepared {
                Ok(Ok(message)) => composer.deliver(Arc::new(message), generation, window, cx),
                Ok(Err(error)) => composer.preparation_failed(error.to_string(), cx),
                Err(_) => {
                    composer.preparation_failed("Attachment preparation stopped.".to_owned(), cx);
                }
            });
        })
        .detach();
    }

    fn preparation_failed(&mut self, problem: String, cx: &mut Context<'_, Self>) {
        self.phase = Phase::Draft;
        self.notice = Some(Notice::Problem(problem));
        self.field.set_editability(Editability::Editable, cx);
        cx.notify();
    }

    fn deliver(
        &mut self,
        message: Arc<Message>,
        generation: PaseoGeneration,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        self.phase = Phase::Sending;
        self.notice = None;
        cx.notify();
        let client = self.client.clone();
        let sending = Arc::clone(&message);
        let sent = self
            .runtime
            .spawn(async move { sending.deliver_on(&client, generation).await });
        cx.spawn_in(window, async move |this, cx| {
            let result = sent.await.unwrap_or(Err(SendError::Transport(
                vessel_app_link::paseo::transport::PaseoError::OutcomeUnknown,
            )));
            let _closed = this.update_in(cx, |composer, window, cx| {
                composer.settle(message, result, window, cx);
            });
        })
        .detach();
    }

    fn settle(
        &mut self,
        message: Arc<Message>,
        result: Result<Receipt, SendError>,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        match result {
            Ok(receipt) => {
                self.clear(window, cx);
                self.notice = Some(match receipt {
                    Receipt::Accepted => Notice::Sent,
                    Receipt::Queued => Notice::DaemonQueued,
                });
            }
            Err(error) => {
                // Even a refusal can describe a durable pending receipt. The
                // exact message is the only retry that cannot mint a new turn.
                self.phase = Phase::Retry(message);
                self.notice = Some(Notice::MayHaveSent(error));
            }
        }
        cx.notify();
    }

    fn retry(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        if let Phase::Retry(message) = &self.phase
            && let Some(generation) = self.admitted_generation()
        {
            self.deliver(Arc::clone(message), generation, window, cx);
        }
    }

    fn clear(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        self.phase = Phase::Draft;
        self.notice = None;
        self.attachments.clear();
        self.field.clear(window, cx);
        self.field.set_editability(Editability::Editable, cx);
    }

    fn discard(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        if matches!(self.phase, Phase::Retry(_)) {
            self.clear(window, cx);
            cx.notify();
        }
    }

    fn cancel_queue(&mut self, cx: &mut Context<'_, Self>) {
        if matches!(self.phase, Phase::Queued) {
            self.phase = Phase::Draft;
            self.field.set_editability(Editability::Editable, cx);
            cx.notify();
        }
    }
}
