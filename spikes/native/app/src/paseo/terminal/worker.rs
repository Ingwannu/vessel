//! One selected host/workspace terminal session. The runtime owns both replay
//! parsing and PTY sends, so an old tab cannot write into a replacement slot.

mod pane;

use std::future::pending;
use std::sync::Arc;

use tokio::sync::{OwnedSemaphorePermit, Semaphore, mpsc, watch};
use vessel_app_link::paseo::terminals::{
    Restore, StreamEvent, Terminal, TerminalError as Error, TerminalId, TerminalList,
    TerminalStream, Terminals, Workspace,
};
use vessel_app_link::paseo::transport::{PaseoClient, PaseoConnection, PaseoGeneration};
use vessel_app_view::terminal::grid::{Bracketed, CursorKeys, Scroll, Snapshot};
use vessel_app_view::terminal::{Focus, GridSize, MAX_PASTE_PENDING, TerminalModel};

const COMMANDS: usize = 64;

#[derive(Debug)]
pub(super) enum Action {
    Create(Workspace),
    Open(TerminalId),
    Close(TerminalId),
    Input {
        terminal: TerminalId,
        text: String,
        _budget: OwnedSemaphorePermit,
    },
    Scroll {
        terminal: TerminalId,
        step: ScrollStep,
    },
}

struct ScopedAction {
    generation: PaseoGeneration,
    workspace: Workspace,
    action: Action,
}

#[derive(Debug, Clone, Copy)]
pub(super) enum ScrollStep {
    Earlier(Scroll),
    Later(Scroll),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Surface {
    pub(super) size: Option<GridSize>,
    pub(super) focus: Focus,
}

impl Default for Surface {
    fn default() -> Self {
        Self {
            size: None,
            focus: Focus::Lost,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum Stage {
    #[default]
    Offline,
    Loading,
    Idle,
    Creating,
    Attaching,
    Live,
    Exited,
    Failed,
}

#[derive(Debug)]
pub(super) struct Screen {
    pub(super) grid: Snapshot,
    pub(super) cursor_keys: CursorKeys,
    pub(super) bracketed: Bracketed,
}

#[derive(Debug, Clone, Default)]
pub(super) struct State {
    pub(super) workspace: Option<Workspace>,
    pub(super) generation: Option<PaseoGeneration>,
    pub(super) terminals: Arc<Vec<Terminal>>,
    pub(super) selected: Option<TerminalId>,
    pub(super) stage: Stage,
    pub(super) error: Option<&'static str>,
    pub(super) screen: Option<Arc<Screen>>,
}

pub(super) struct Controls {
    pub(super) workspace: watch::Sender<Option<Workspace>>,
    pub(super) surface: watch::Sender<Surface>,
    actions: mpsc::Sender<ScopedAction>,
    budget: Arc<Semaphore>,
    pub(super) state: watch::Receiver<State>,
}

impl Controls {
    pub(super) fn start(
        client: PaseoClient,
        runtime: &tokio::runtime::Handle,
        workspace: Option<Workspace>,
    ) -> Self {
        let (workspace, selection) = watch::channel(workspace);
        let (surface, geometry) = watch::channel(Surface::default());
        let (actions, commands) = mpsc::channel(COMMANDS);
        let (output, state) = watch::channel(State::default());
        drop(runtime.spawn(run(client, selection, geometry, commands, output)));
        Self {
            workspace,
            surface,
            actions,
            state,
            budget: Arc::new(Semaphore::new(MAX_PASTE_PENDING)),
        }
    }

    pub(super) fn submit(&self, state: &State, action: Action) -> bool {
        let (Some(generation), Some(workspace)) = (state.generation, state.workspace.clone())
        else {
            return false;
        };
        self.actions
            .try_send(ScopedAction {
                generation,
                workspace,
                action,
            })
            .is_ok()
    }

    pub(super) fn input(&self, terminal: TerminalId, text: String) -> Option<Action> {
        let length = u32::try_from(text.len()).ok()?;
        let budget = Arc::clone(&self.budget)
            .try_acquire_many_owned(length)
            .ok()?;
        Some(Action::Input {
            terminal,
            text,
            _budget: budget,
        })
    }
}

#[derive(Default)]
struct Worker {
    generation: Option<PaseoGeneration>,
    list: Option<TerminalList>,
    stream: Option<TerminalStream>,
    state: State,
    pane: Pane,
    surface: Surface,
}

#[derive(Default)]
struct Pane {
    model: Option<TerminalModel>,
    scroll: Scroll,
    claimed: Option<GridSize>,
    recovered: bool,
}

enum Tick {
    Selection,
    Surface,
    Connection,
    List(Result<Vec<Terminal>, Error>),
    Stream(Result<StreamEvent, Error>),
    Action(ScopedAction),
    Stop,
}

async fn run(
    client: PaseoClient,
    mut workspace: watch::Receiver<Option<Workspace>>,
    mut surface: watch::Receiver<Surface>,
    mut actions: mpsc::Receiver<ScopedAction>,
    output: watch::Sender<State>,
) {
    let mut connection = client.connection();
    let mut worker = Worker::default();
    loop {
        let selected = workspace.borrow_and_update().clone();
        let generation = connected(&connection.borrow_and_update());
        let geometry = *surface.borrow_and_update();
        if worker.generation != generation || worker.state.workspace != selected {
            worker.rebind(&client, generation, selected, &output).await;
        }
        if worker.surface != geometry {
            worker.measure(geometry).await;
        }
        drop(output.send_replace(worker.state.clone()));

        let tick = tokio::select! {
            result = workspace.changed() => if result.is_ok() { Tick::Selection } else { Tick::Stop },
            result = connection.changed() => if result.is_ok() { Tick::Connection } else { Tick::Stop },
            result = surface.changed() => if result.is_ok() { Tick::Surface } else { Tick::Stop },
            action = actions.recv() => action.map_or(Tick::Stop, Tick::Action),
            listed = next_list(&mut worker.list) => Tick::List(listed),
            frame = next_frame(&mut worker.stream) => Tick::Stream(frame),
        };
        match tick {
            Tick::Stop => break,
            Tick::Selection | Tick::Surface | Tick::Connection => {}
            Tick::List(listed) => worker.listed(&client, listed).await,
            Tick::Stream(frame) => worker.frame(&client, frame, &output).await,
            Tick::Action(action) => {
                // An action queued during a reconnect or workspace switch belongs
                // to the page that received it, even if the terminal ID survives.
                if worker.generation == Some(action.generation)
                    && worker.state.workspace.as_ref() == Some(&action.workspace)
                    && connected(&connection.borrow()) == Some(action.generation)
                    && workspace.borrow().as_ref() == Some(&action.workspace)
                {
                    worker.act(&client, action.action, &output).await;
                }
            }
        }
    }
    worker.release().await;
}

fn connected(connection: &PaseoConnection) -> Option<PaseoGeneration> {
    match connection {
        PaseoConnection::Connected { generation, .. } => Some(*generation),
        PaseoConnection::Connecting | PaseoConnection::Disconnected { .. } => None,
    }
}

async fn next_list(list: &mut Option<TerminalList>) -> Result<Vec<Terminal>, Error> {
    match list {
        Some(list) => list.next().await,
        None => pending().await,
    }
}

async fn next_frame(stream: &mut Option<TerminalStream>) -> Result<StreamEvent, Error> {
    match stream {
        Some(stream) => stream.next().await,
        None => pending().await,
    }
}

impl Worker {
    async fn release(&mut self) {
        self.detach().await;
        if let Some(list) = self.list.take() {
            list.release().await;
        }
    }

    async fn detach(&mut self) {
        if let Some(stream) = self.stream.take() {
            stream.release().await;
        }
        self.pane.claimed = None;
    }

    async fn rebind(
        &mut self,
        client: &PaseoClient,
        generation: Option<PaseoGeneration>,
        workspace: Option<Workspace>,
        output: &watch::Sender<State>,
    ) {
        self.release().await;
        let same = self.state.workspace == workspace;
        let selected = self.state.selected.take().filter(|_| same);
        self.generation = generation;
        self.state = State {
            workspace,
            generation,
            selected,
            ..State::default()
        };
        self.pane = Pane::default();
        let (Some(terminals), Some(workspace)) =
            (self.service(client), self.state.workspace.clone())
        else {
            return;
        };
        self.state.stage = Stage::Loading;
        drop(output.send_replace(self.state.clone()));
        if self.observe(&terminals, workspace).await
            && let Some(terminal) = self.state.selected.clone()
        {
            self.open(&terminals, terminal, output).await;
        }
    }

    fn service(&self, client: &PaseoClient) -> Option<Terminals> {
        self.generation
            .map(|generation| Terminals::new(client.clone(), generation))
    }

    async fn observe(&mut self, terminals: &Terminals, workspace: Workspace) -> bool {
        let Ok(mut list) = terminals.observe(workspace).await else {
            self.state.error = Some("Could not list workspace terminals");
            if self.state.stage == Stage::Loading {
                self.state.stage = Stage::Failed;
            }
            return false;
        };
        self.set_terminals(list.take_initial()).await;
        self.list = Some(list);
        true
    }

    async fn listed(&mut self, client: &PaseoClient, listed: Result<Vec<Terminal>, Error>) {
        match listed {
            Ok(terminals) => self.set_terminals(terminals).await,
            Err(Error::Lagged) => {
                if let Some(list) = self.list.take() {
                    list.release().await;
                }
                if let (Some(terminals), Some(workspace)) =
                    (self.service(client), self.state.workspace.clone())
                {
                    let _observing = self.observe(&terminals, workspace).await;
                }
            }
            Err(_) => {
                if let Some(list) = self.list.take() {
                    list.release().await;
                }
                self.state.error = Some("Could not follow workspace terminals");
            }
        }
    }

    async fn set_terminals(&mut self, mut terminals: Vec<Terminal>) {
        terminals.retain(|terminal| !terminal.is_script());
        self.state.terminals = Arc::new(terminals);
        if let Some(selected) = self.state.selected.as_ref() {
            if !self.contains(selected) {
                self.detach().await;
                self.state.selected = None;
                self.state.screen = None;
                self.state.stage = Stage::Idle;
            }
        } else if self.state.stage == Stage::Loading {
            self.state.stage = Stage::Idle;
        }
    }

    fn contains(&self, id: &TerminalId) -> bool {
        self.state
            .terminals
            .iter()
            .any(|terminal| terminal.id() == id)
    }

    async fn act(&mut self, client: &PaseoClient, action: Action, output: &watch::Sender<State>) {
        let Some(terminals) = self.service(client) else {
            return;
        };
        match action {
            Action::Create(workspace) if self.state.workspace.as_ref() == Some(&workspace) => {
                self.create(&terminals, &workspace, output).await;
            }
            Action::Open(id) if self.contains(&id) => {
                self.open(&terminals, id, output).await;
            }
            Action::Close(id) if self.contains(&id) => self.close(&terminals, &id).await,
            Action::Input {
                terminal,
                text,
                _budget: budget,
            } if self.live(&terminal) => {
                self.input(&text).await;
                drop(budget);
            }
            Action::Scroll { terminal, step } if self.live(&terminal) => self.scroll(step),
            Action::Create(_)
            | Action::Open(_)
            | Action::Close(_)
            | Action::Input { .. }
            | Action::Scroll { .. } => {}
        }
    }

    async fn create(
        &mut self,
        terminals: &Terminals,
        workspace: &Workspace,
        output: &watch::Sender<State>,
    ) {
        let previous = self.state.stage;
        self.state.stage = Stage::Creating;
        self.state.error = None;
        drop(output.send_replace(self.state.clone()));
        let Ok(terminal) = terminals.create(workspace).await else {
            self.state.stage = previous;
            self.state.error = Some("Could not create terminal");
            return;
        };
        let id = terminal.id().clone();
        if !self.contains(&id) {
            Arc::make_mut(&mut self.state.terminals).push(terminal);
        }
        self.open(terminals, id, output).await;
    }

    async fn open(&mut self, terminals: &Terminals, id: TerminalId, output: &watch::Sender<State>) {
        if self.live(&id) {
            return;
        }
        self.detach().await;
        self.state.selected = Some(id.clone());
        self.state.screen = None;
        self.state.error = None;
        self.state.stage = Stage::Attaching;
        self.pane = Pane::default();
        drop(output.send_replace(self.state.clone()));
        self.attach(terminals, id, Restore::Full).await;
    }

    async fn attach(&mut self, terminals: &Terminals, id: TerminalId, restore: Restore) {
        let attached = match terminals.attach(id.clone(), restore).await {
            Err(Error::Lagged) if restore == Restore::Full => {
                self.pane.recovered = true;
                terminals.attach(id, Restore::Visible).await
            }
            result => result,
        };
        match attached {
            Ok(stream) => self.stream = Some(stream),
            Err(_) => self.fail("Could not attach to terminal"),
        }
    }

    async fn close(&mut self, terminals: &Terminals, id: &TerminalId) {
        if terminals.close(id).await.is_err() {
            self.state.error = Some("Could not close terminal");
            return;
        }
        if self.state.selected.as_ref() == Some(id) {
            self.detach().await;
            self.state.selected = None;
            self.state.screen = None;
            self.state.stage = Stage::Idle;
        }
        Arc::make_mut(&mut self.state.terminals).retain(|terminal| terminal.id() != id);
        self.state.error = None;
    }

    fn live(&self, id: &TerminalId) -> bool {
        self.state.stage == Stage::Live
            && self
                .stream
                .as_ref()
                .is_some_and(|stream| stream.terminal() == id)
    }

    fn fail(&mut self, message: &'static str) {
        self.state.stage = Stage::Failed;
        self.state.error = Some(message);
    }
}
