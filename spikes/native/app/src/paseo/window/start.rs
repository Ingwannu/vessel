//! An explicit local launch action. The resulting process never owns UI
//! readiness or navigation. Authenticated transport status provides both.

use gpui::{Context, Task};
use vessel_app_link::paseo::transport::PaseoError;

use super::{Connection, Desktop};
use crate::paseo::daemon_start::{self, StartOutcome};

#[derive(Default)]
pub(super) struct Start {
    pending: Option<Task<()>>,
    feedback: Option<String>,
}

impl Start {
    pub(super) fn connected(&mut self) {
        self.feedback = None;
    }

    pub(super) fn feedback(&self) -> Option<&str> {
        self.feedback.as_deref()
    }

    pub(super) fn pending(&self) -> bool {
        self.pending.is_some()
    }
}

impl Desktop {
    pub(super) fn can_start(&self) -> bool {
        self.local.is_some()
            && self.scope.as_ref().is_some_and(|scope| {
                scope.target.is_none()
                    && matches!(
                        scope.connection,
                        Connection::Reconnecting(
                            PaseoError::IdentityUnavailable
                                | PaseoError::ConnectFailed
                                | PaseoError::Disconnected
                        )
                    )
            })
    }

    pub(super) fn start_daemon(&mut self, cx: &mut Context<'_, Self>) {
        if !self.can_start() || self.start.pending() {
            return;
        }
        let (Some(local), Some(manager)) = (&self.local, &self.manager) else {
            return;
        };
        self.start.feedback = None;
        let local = local.clone();
        let start = manager
            .runtime
            .spawn(daemon_start::start(local.home, local.port));
        self.start.pending = Some(cx.spawn(async move |this, cx| {
            let feedback = match start.await {
                Ok(Ok(StartOutcome::AlreadyListening | StartOutcome::AwaitingConnection)) => {
                    "Waiting for the daemon to authenticate".to_owned()
                }
                Ok(Err(error)) => error.to_string(),
                Err(_error) => "The local start task stopped".to_owned(),
            };
            let _updated = this.update(cx, |this, cx| {
                this.start.pending = None;
                if this.can_start() {
                    this.start.feedback = Some(feedback);
                }
                cx.notify();
            });
        }));
        cx.notify();
    }
}
