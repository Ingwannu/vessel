//! Submit and reconcile a held launch intent. A lost response never supplies
//! an agent ID and never authorizes automatically sending another creation.

use std::sync::Arc;

use gpui::{Context, Window};
use vessel_app_link::paseo::projects::creation::{AgentCreation, CreatedAgent, CreationStatus};

use super::{AgentLaunchForm, Operation, Recovery, State};

impl AgentLaunchForm {
    pub(super) fn submit_draft(&mut self, cx: &mut Context<'_, Self>) {
        if !self.editable() || self.active_generation(cx).is_none() {
            return;
        }
        let Some(preset) = self.chosen_preset() else {
            return;
        };
        let result = AgentCreation::prepare(
            self.workspace.clone(),
            preset,
            &self.mode,
            &self.title.text(cx),
            self.prompt.text(cx),
        );
        match result {
            Ok(intent) => self.run(Arc::new(intent), Operation::Submit, cx),
            Err(error) => {
                self.state = State::Rejected(error.to_string());
                cx.notify();
            }
        }
    }

    pub(super) fn recover(&mut self, operation: Operation, cx: &mut Context<'_, Self>) {
        let State::Uncertain {
            intent, recovery, ..
        } = &self.state
        else {
            return;
        };
        if matches!(operation, Operation::Check) || *recovery == Recovery::SameIntent {
            self.run(Arc::clone(intent), operation, cx);
        }
    }

    fn run(
        &mut self,
        intent: Arc<AgentCreation>,
        operation: Operation,
        cx: &mut Context<'_, Self>,
    ) {
        let Some(generation) = self.active_generation(cx) else {
            return;
        };
        if self.request.is_some() {
            return;
        }
        self.state = State::Pending(operation);
        self.set_editability(cx);
        let client = self.page.client.clone();
        let request_intent = Arc::clone(&intent);
        let request = self.page.runtime.spawn(async move {
            match operation {
                Operation::Submit => request_intent.submit(&client, generation).await,
                Operation::Check => request_intent.check(&client, generation).await,
            }
        });
        self.request = Some(cx.spawn(async move |this, cx| {
            let settled = match request.await {
                Ok(Ok(status)) => status,
                Ok(Err(error))
                    if matches!(operation, Operation::Submit) && !error.outcome_unknown() =>
                {
                    CreationStatus::Failed(error.to_string())
                }
                Ok(Err(error)) => CreationStatus::Unknown(error.to_string()),
                Err(_) => {
                    CreationStatus::Unknown("The launch response was interrupted.".to_owned())
                }
            };
            let _updated = this.update(cx, |this, cx| this.finish(intent, settled, cx));
        }));
        cx.notify();
    }

    fn finish(
        &mut self,
        intent: Arc<AgentCreation>,
        settled: CreationStatus,
        cx: &mut Context<'_, Self>,
    ) {
        self.request = None;
        self.state = match settled {
            CreationStatus::Created(agent) => {
                self.publish(&agent, cx);
                State::Created(agent)
            }
            CreationStatus::Partial { agent, reason } => State::Partial { agent, reason },
            CreationStatus::Failed(reason) => State::Rejected(reason),
            CreationStatus::Unknown(reason) => State::Uncertain {
                intent,
                reason,
                recovery: Recovery::Check,
            },
            CreationStatus::Pending => State::Uncertain {
                intent,
                reason: "The host is still creating the agent.".to_owned(),
                recovery: Recovery::Check,
            },
            CreationStatus::Absent => State::Uncertain {
                intent,
                reason: "The host has no receipt yet. You can retry the same request.".to_owned(),
                recovery: Recovery::SameIntent,
            },
        };
        self.set_editability(cx);
        cx.notify();
    }

    pub(super) fn open_created(&self, _window: &mut Window, cx: &mut Context<'_, Self>) {
        if let State::Created(agent) | State::Partial { agent, .. } = &self.state {
            self.publish(agent, cx);
        }
    }

    fn publish(&self, agent: &CreatedAgent, cx: &mut Context<'_, Self>) {
        // A request can finish while another workspace is selected. Retain its
        // receipt in the original form and leave the new workspace's tab alone.
        if self.active_generation(cx).is_none() {
            return;
        }
        self.page.selection.update(cx, |selection, cx| {
            if selection.agent_id.as_deref() != Some(agent.as_str()) {
                selection.agent_id = Some(agent.as_str().to_owned());
            }
            // Opening an already selected agent still asks the shell to show it.
            cx.notify();
        });
    }
}
