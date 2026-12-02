//! Dispatch user actions only after the runtime validates their workspace generation.

use std::sync::Arc;

use tokio::sync::watch;
use vessel_app_link::paseo::terminals::{ProfileId, TerminalId, Terminals, Workspace};
use vessel_app_link::paseo::transport::PaseoClient;

use super::tabs::Tab;
use super::{Action, Stage, State, Worker};

impl Worker {
    pub(super) async fn act(
        &mut self,
        client: &PaseoClient,
        action: Action,
        output: &watch::Sender<State>,
    ) {
        let Some(terminals) = self.service(client) else {
            return;
        };
        match action {
            Action::Create { workspace, profile } => {
                self.create(&terminals, &workspace, profile.as_ref(), output)
                    .await;
            }
            Action::Open(id) => {
                if let Some(tab) = self.tab(&id).cloned().or_else(|| self.shell_tab(&id)) {
                    self.open_existing(&terminals, tab, output).await;
                }
            }
            Action::Navigate(navigation) => {
                if let Some(tab) = self.navigation_target(navigation).cloned()
                    && self.state.selected.as_ref() != Some(&tab.id)
                {
                    self.open_existing(&terminals, tab, output).await;
                }
            }
            Action::Detach(id) => self.remove_tab(&terminals, &id, output).await,
            Action::Close(id) => self.close(&terminals, &id, output).await,
            Action::Script { name, action } => {
                self.change_script(&terminals, &name, action, output).await;
            }
            Action::ScriptOutput(name) => self.script_output(&terminals, &name, output).await,
            Action::Input {
                terminal,
                text,
                _budget: budget,
            } => {
                if self.live(&terminal) {
                    self.input(&text).await;
                }
                drop(budget);
            }
            Action::Scroll { terminal, step } => {
                if self.live(&terminal) {
                    self.scroll(step);
                }
            }
        }
    }

    async fn create(
        &mut self,
        terminals: &Terminals,
        workspace: &Workspace,
        profile: Option<&ProfileId>,
        output: &watch::Sender<State>,
    ) {
        if self.state.workspace.as_ref() != Some(workspace) {
            return;
        }
        let advertised = profile.and_then(|id| {
            self.state
                .profiles
                .entries()
                .iter()
                .find(|profile| profile.id() == id)
                .cloned()
        });
        if profile.is_some() && advertised.is_none() {
            self.state.error = Some("The terminal profile is no longer available");
            return;
        }
        let previous = self.state.stage;
        self.state.stage = Stage::Creating;
        self.state.error = None;
        drop(output.send_replace(self.state.clone()));
        let created = match advertised {
            Some(profile) => terminals.create_profile(workspace, &profile).await,
            None => terminals.create(workspace).await,
        };
        let Ok(terminal) = created else {
            self.state.stage = previous;
            self.state.error = Some("Could not create terminal");
            return;
        };
        let tab = Tab::shell(&terminal);
        if self.shell_tab(&tab.id).is_none() {
            Arc::make_mut(&mut self.state.terminals).push(terminal);
        }
        self.open(terminals, tab, output).await;
    }

    async fn close(
        &mut self,
        terminals: &Terminals,
        id: &TerminalId,
        output: &watch::Sender<State>,
    ) {
        if self.shell_tab(id).is_none() {
            return;
        }
        if terminals.close(id).await.is_err() {
            self.state.error = Some("Could not close terminal");
            return;
        }
        Arc::make_mut(&mut self.state.terminals).retain(|terminal| terminal.id() != id);
        self.remove_tab(terminals, id, output).await;
        self.visits.remove(id);
        self.state.error = None;
    }
}
