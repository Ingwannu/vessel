//! Keep workspace tab identity separate from the live cursor on the wire.
//! Selecting a tab restores a fresh daemon snapshot for its original PTY.

use std::collections::VecDeque;
use std::sync::Arc;

use tokio::sync::watch;
use vessel_app_link::paseo::terminals::{
    Restore, Script, ScriptName, Terminal, TerminalId, Terminals, Workspace,
};

use super::{Navigation, Pane, Screen, Stage, State, Worker};

const WORKSPACES: usize = 16;
const SCREENS: usize = 3;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::paseo::terminal) enum Kind {
    Shell,
    Script(ScriptName),
}

#[derive(Debug, Clone)]
pub(in crate::paseo::terminal) struct Tab {
    pub(in crate::paseo::terminal) id: TerminalId,
    pub(in crate::paseo::terminal) label: String,
    pub(in crate::paseo::terminal) kind: Kind,
}

impl Tab {
    pub(super) fn shell(terminal: &Terminal) -> Self {
        Self {
            id: terminal.id().clone(),
            label: terminal.label().to_owned(),
            kind: Kind::Shell,
        }
    }

    pub(super) fn script(script: &Script) -> Option<Self> {
        Some(Self {
            id: script.terminal()?.clone(),
            label: script.name().label().to_owned(),
            kind: Kind::Script(script.name().clone()),
        })
    }
}

#[derive(Default)]
pub(super) struct Visits {
    workspaces: VecDeque<(Workspace, Visit)>,
    frames: VecDeque<(TerminalId, Arc<Screen>)>,
}

#[derive(Default)]
pub(super) struct Visit {
    pub(super) tabs: Arc<Vec<Tab>>,
    pub(super) selected: Option<TerminalId>,
}

impl Visits {
    pub(super) fn switch(&mut self, from: &State, to: Option<&Workspace>) -> Visit {
        self.frames.clear();
        if let Some(old) = &from.workspace {
            self.workspaces.retain(|(workspace, _)| workspace != old);
            self.workspaces.push_front((
                old.clone(),
                Visit {
                    tabs: Arc::clone(&from.tabs),
                    selected: from.selected.clone(),
                },
            ));
            self.workspaces.truncate(WORKSPACES);
        }
        let Some(new) = to else {
            return Visit::default();
        };
        let index = self
            .workspaces
            .iter()
            .position(|(workspace, _)| workspace == new);
        index
            .and_then(|index| self.workspaces.remove(index))
            .map_or_else(Visit::default, |(_, visit)| visit)
    }

    fn save(&mut self, id: TerminalId, screen: Arc<Screen>) {
        self.frames.retain(|(cached, _)| cached != &id);
        self.frames.push_front((id, screen));
        self.frames.truncate(SCREENS);
    }

    pub(super) fn remove(&mut self, id: &TerminalId) {
        self.frames.retain(|(cached, _)| cached != id);
    }

    fn frame(&self, id: &TerminalId) -> Option<Arc<Screen>> {
        self.frames
            .iter()
            .find(|(cached, _)| cached == id)
            .map(|(_, screen)| Arc::clone(screen))
    }
}

impl Worker {
    pub(super) fn tab(&self, id: &TerminalId) -> Option<&Tab> {
        self.state.tabs.iter().find(|tab| &tab.id == id)
    }

    pub(super) fn navigation_target(&self, navigation: Navigation) -> Option<&Tab> {
        let tabs = &self.state.tabs;
        let current = self
            .state
            .selected
            .as_ref()
            .and_then(|id| tabs.iter().position(|tab| &tab.id == id));
        tabs.get(navigation.index(tabs.len(), current)?)
    }

    pub(super) fn shell_tab(&self, id: &TerminalId) -> Option<Tab> {
        self.state
            .terminals
            .iter()
            .find(|terminal| !terminal.is_script() && terminal.id() == id)
            .map(Tab::shell)
    }

    pub(super) async fn open(
        &mut self,
        terminals: &Terminals,
        tab: Tab,
        output: &watch::Sender<State>,
    ) {
        if self.live(&tab.id) {
            return;
        }
        self.select_tab(&tab).await;
        self.state.stage = Stage::Attaching;
        drop(output.send_replace(self.state.clone()));
        self.attach(terminals, tab.id, Restore::Full).await;
    }

    async fn select_tab(&mut self, tab: &Tab) {
        self.detach().await;
        if self.state.selected.as_ref() != Some(&tab.id) {
            self.cache_screen();
            self.state.screen = self.visits.frame(&tab.id);
        }
        self.state.selected = Some(tab.id.clone());
        self.state.error = None;
        self.pane = Pane::default();
        if let Some(screen) = &self.state.screen {
            self.pane.scroll = screen.scroll;
        }
        let tabs = Arc::make_mut(&mut self.state.tabs);
        if let Some(known) = tabs.iter_mut().find(|known| known.id == tab.id) {
            known.label.clone_from(&tab.label);
        } else {
            tabs.push(tab.clone());
        }
    }

    fn cache_screen(&mut self) {
        if let (Some(id), Some(screen)) = (self.state.selected.clone(), self.state.screen.take()) {
            self.visits.save(id, screen);
        }
    }

    pub(super) async fn open_existing(
        &mut self,
        terminals: &Terminals,
        tab: Tab,
        output: &watch::Sender<State>,
    ) {
        if tab.kind == Kind::Shell && self.shell_tab(&tab.id).is_none() {
            self.select_tab(&tab).await;
            self.state.stage = Stage::Exited;
        } else {
            self.open(terminals, tab, output).await;
        }
    }

    pub(super) async fn remove_tab(
        &mut self,
        terminals: &Terminals,
        id: &TerminalId,
        output: &watch::Sender<State>,
    ) {
        Arc::make_mut(&mut self.state.tabs).retain(|tab| &tab.id != id);
        if self.state.selected.as_ref() != Some(id) {
            return;
        }
        if let Some(tab) = self.state.tabs.last().cloned() {
            self.open_existing(terminals, tab, output).await;
        } else {
            self.cache_screen();
            self.detach().await;
            self.state.selected = None;
            self.state.stage = Stage::Idle;
        }
    }
}
