//! Refresh optional profile and script discovery independently of PTY attachment.

use std::sync::Arc;

use tokio::sync::{mpsc, watch};
use vessel_app_link::paseo::terminals::{
    CatalogChange, Profile, Script, ScriptAction, ScriptLifecycle, ScriptName, TerminalError,
    Terminals, Workspace,
};

use super::tabs::Tab;
use super::{State, Worker};

#[derive(Debug, Clone, Default)]
pub(in crate::paseo::terminal) enum Catalog<T> {
    #[default]
    Loading,
    Ready(Arc<Vec<T>>),
    Unavailable,
}

impl<T> Catalog<T> {
    pub(in crate::paseo::terminal) fn entries(&self) -> &[T] {
        match self {
            Self::Ready(entries) => entries,
            Self::Loading | Self::Unavailable => &[],
        }
    }
}

pub(super) enum Update {
    Profiles(Result<Vec<Profile>, TerminalError>),
    Scripts(Result<Vec<Script>, TerminalError>),
    ScriptsChanged,
}

pub(super) fn observe(terminals: Terminals, workspace: Workspace) -> mpsc::Receiver<Update> {
    let (out, updates) = mpsc::channel(4);
    drop(tokio::spawn(async move {
        let mut changes = terminals.catalog_changes(workspace.clone()).await.ok();
        refresh(&out, &terminals, &workspace).await;
        if let Some(active) = changes.as_mut() {
            loop {
                let update = tokio::select! {
                    () = out.closed() => break,
                    update = active.next() => update,
                };
                match update {
                    Ok(CatalogChange::Profiles) => {
                        let _closed = out.send(Update::Profiles(terminals.profiles().await)).await;
                    }
                    Ok(CatalogChange::Scripts) | Err(TerminalError::Lagged) => {
                        let _closed = out.send(Update::ScriptsChanged).await;
                    }
                    Err(_) => break,
                }
            }
        }
        if let Some(active) = changes {
            active.release().await;
        }
    }));
    updates
}

async fn refresh(out: &mpsc::Sender<Update>, terminals: &Terminals, workspace: &Workspace) {
    // Optional capabilities should be discovered in parallel on the same
    // generation, while the terminal attachment keeps consuming frames.
    let (profiles, scripts) = tokio::join!(terminals.profiles(), terminals.scripts(workspace));
    let _profiles = out.send(Update::Profiles(profiles)).await;
    let _scripts = out.send(Update::Scripts(scripts)).await;
}

impl Worker {
    pub(super) async fn catalog_update(&mut self, terminals: &Terminals, update: Update) {
        match update {
            Update::Profiles(profiles) => {
                self.state.profiles = match profiles {
                    Ok(profiles) => Catalog::Ready(Arc::new(profiles)),
                    Err(_) => Catalog::Unavailable,
                };
            }
            Update::Scripts(scripts) => self.store_scripts(scripts),
            Update::ScriptsChanged => {
                if let Some(workspace) = &self.state.workspace {
                    // Script receipt mutations and status refresh serialize here.
                    // An earlier push cannot overwrite a later Run or Stop receipt.
                    let scripts = terminals.scripts(workspace).await;
                    self.store_scripts(scripts);
                }
            }
        }
    }

    fn store_scripts(&mut self, scripts: Result<Vec<Script>, TerminalError>) {
        self.state.scripts = match scripts {
            Ok(scripts) => Catalog::Ready(Arc::new(scripts)),
            Err(_) => Catalog::Unavailable,
        };
    }

    pub(super) async fn change_script(
        &mut self,
        terminals: &Terminals,
        name: &ScriptName,
        action: ScriptAction,
        output: &watch::Sender<State>,
    ) {
        let Some(workspace) = &self.state.workspace else {
            return;
        };
        let Some(previous) = self
            .state
            .scripts
            .entries()
            .iter()
            .find(|script| script.name() == name)
        else {
            return;
        };
        if !matches!(
            (action, previous.lifecycle()),
            (ScriptAction::Run, ScriptLifecycle::Stopped)
                | (ScriptAction::Stop, ScriptLifecycle::Running)
        ) {
            return;
        }
        self.state.error = None;
        let result = terminals.script(workspace, name, action).await;
        let Ok(script) = result else {
            self.state.error = Some("Could not change the workspace script");
            return;
        };
        let tab = matches!(action, ScriptAction::Run)
            .then(|| Tab::script(&script))
            .flatten();
        if let Catalog::Ready(entries) = &mut self.state.scripts
            && let Some(found) = Arc::make_mut(entries)
                .iter_mut()
                .find(|entry| entry.name() == name)
        {
            *found = script;
        }
        if let Some(tab) = tab {
            self.open(terminals, tab, output).await;
        }
    }

    pub(super) async fn script_output(
        &mut self,
        terminals: &Terminals,
        name: &ScriptName,
        output: &watch::Sender<State>,
    ) {
        if let Some(tab) = self
            .state
            .scripts
            .entries()
            .iter()
            .find(|script| script.name() == name)
            .and_then(Tab::script)
        {
            self.open(terminals, tab, output).await;
        }
    }
}
