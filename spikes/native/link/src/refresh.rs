//! The link task's refresh and connection (`State::refresh`, `connect`, `hand_kept`, `keep_commands`), moved unchanged out of the crate root.
//!
//! [Decision Log]
//! - Purpose: the link task's refresh and connection sit beside the crate root, which then
//!   fits its 500-line budget and leaves the size list, so packages can
//!   register a module and a hub without growing a listed file.
//! - Constraint: connection admission and retirement are hooks into the one
//!   connection owner. Its module owns identity and read-refusal policy;
//!   this module retains the existing refresh and connection path.
//! - Alternatives: raise the root's recorded size (the list only shrinks).
//! - Choice: a child module of the crate root, as `options.rs` is.
//! - Cost: one more file; no API, behaviour or dependency change.

use super::{Connected, Event, KeptLists, LinkError, State, machines, nodes, offers};
use chrono::Utc;
use vessel_app_view::{Agent, Fleet, Machine, machine_book};
use vessel_client::{
    NodeClient,
    book::{BookEntry, NodeName},
};
use vessel_proto::{AgentCommand, HarnessRef, ProtocolVersion};

impl State {
    pub(crate) async fn reload(&mut self) {
        self.retire_connections().await;
        self.refresh().await;
    }
    /// List every machine's sessions, connecting to those not connected.
    pub(super) async fn refresh(&mut self) {
        let book = match self.saved_entries().await {
            Ok(book) => book,
            Err(machine_book::Failure::File(fault)) => {
                self.emit(Event::BookUnreadable(fault)).await;
                return;
            }
            Err(failure) => {
                self.emit(Event::Machines(machines::Answer::Read(Err(failure))))
                    .await;
                return;
            }
        };
        self.reconcile_connections(&book).await;
        let own = hostname::get()
            .ok()
            .and_then(|name| name.into_string().ok());
        let mut this_computer = Vec::new();
        let mut machines = Vec::with_capacity(book.len());
        for (book_name, entry) in book {
            let (machine, local) = self
                .read_saved_machine(&book_name, &entry, own.as_deref())
                .await;
            this_computer.extend(local);
            machines.push(machine);
        }
        self.session_connections_changed();
        self.emit(Event::ThisComputer(this_computer)).await;
        self.emit(Event::Fleet(Fleet {
            machines,
            read_at: Some(Utc::now()),
        }))
        .await;
    }

    pub(crate) async fn refresh_selected(
        &mut self,
        wanted: &machine_book::Name,
    ) -> Result<Machine, machine_book::Failure> {
        let (name, entry) = self
            .saved_entries()
            .await?
            .into_iter()
            .find(|(name, _)| name.as_str() == wanted.as_str())
            .ok_or(machine_book::Failure::Missing)?;
        self.reconcile_connection(name.as_str(), &entry).await;
        let (mut machine, _) = self.read_saved_machine(&name, &entry, None).await;
        if machine.node.is_some() && machine.connection_epoch.is_none() {
            // A previously admitted transport may have closed just before
            // this click. The read retired it, so dial its saved route once.
            (machine, _) = self.read_saved_machine(&name, &entry, None).await;
        }
        self.session_connections_changed();
        Ok(machine)
    }

    /// The normal connection and session read, shared by periodic refresh
    /// and an explicit selected retry. Locality is from the full fleet read.
    async fn read_saved_machine(
        &mut self,
        book_name: &NodeName,
        entry: &BookEntry,
        own: Option<&str>,
    ) -> (Machine, Option<vessel_proto::NodeId>) {
        let name = book_name.as_str().to_owned();
        let fresh = !self.clients.contains_key(&name);
        let reach = if let Some(connected) = self.clients.get(&name) {
            Ok(connected.clone())
        } else {
            let reach = self.connect(&name, entry).await;
            if let Ok(connected) = &reach {
                self.connection_ready(book_name, &connected.client).await;
            }
            reach
        };
        match reach {
            Ok(connected) => {
                let node = connected.client.node();
                let local = own
                    .filter(|own| on_this_computer(node, own))
                    .map(|_| node.id);
                let machine = self.read_sessions(name, connected).await;
                if fresh {
                    self.presence_connected(book_name.as_str());
                    self.terminal_notices_connected(book_name.as_str());
                }
                (machine, local)
            }
            Err(error) => (Machine::unreachable(name, &error.to_string()), None),
        }
    }

    pub(super) async fn connect(
        &mut self,
        name: &str,
        entry: &BookEntry,
    ) -> Result<Connected, LinkError> {
        let client = nodes::connect(entry, nodes::client_info(&self.label)).await?;
        let harnesses = match client.harnesses().await {
            Ok(harnesses) => harnesses,
            Err(error) => {
                tracing::warn!(%error, "could not list the machine's agents");
                Vec::new()
            }
        };
        // `agent.list` (protocol 11) names every agent the node knows, the
        // ones not installed too; `harness.list` only the installed.
        let agents = if client.protocol() >= ProtocolVersion::new(11) {
            match client.call(vessel_proto::agents::ListAgents {}).await {
                Ok(known) => Agent::known(&harnesses, &known),
                Err(error) => {
                    tracing::warn!(%error, "could not read the node's agent list");
                    Agent::all(&harnesses)
                }
            }
        } else {
            Agent::all(&harnesses)
        };
        self.admit_connection(name, entry, client, agents)
    }

    /// A machine just connected: the lists its agents gave last time, if
    /// any are kept ([`Event::OptionsKept`]).
    pub(super) async fn hand_kept(&self, machine: &str, client: &NodeClient) {
        let node = &client.node().id;
        let lists: Vec<KeptLists> = match self.offers.lock() {
            Ok(store) => store
                .for_node(node)
                .into_iter()
                .filter(|kept| kept.profile.is_none())
                .map(|kept| KeptLists {
                    harness: kept.agent.clone(),
                    options: kept.options.clone(),
                    commands: kept.commands.clone(),
                })
                .collect(),
            Err(_poisoned) => Vec::new(),
        };
        if !lists.is_empty() {
            self.emit(Event::OptionsKept {
                machine: machine.to_owned(),
                lists,
            })
            .await;
        }
    }

    /// Keep a session's reported commands for `harness` on `machine`'s
    /// node (by its id, as its options are); a machine not connected has no
    /// id to keep them under, and they are dropped (its next session
    /// reports them again).
    pub(super) fn keep_commands(
        &self,
        machine: &str,
        harness: HarnessRef,
        commands: Vec<AgentCommand>,
    ) {
        let Ok(client) = self.client(machine) else {
            return;
        };
        drop(tokio::spawn(offers::keep_answer(
            std::sync::Arc::clone(&self.offers),
            client.node().id,
            harness,
            offers::Said::Commands(commands),
            Utc::now(),
        )));
    }
}

/// Whether `node` runs on this computer, named `own` (TRACKER 816).
fn on_this_computer(node: &vessel_proto::NodeInfo, own: &str) -> bool {
    use vessel_app_view::this_computer::{Host, is_this_computer};
    is_this_computer(
        Host {
            hostname: &node.hostname,
            os: &node.os,
        },
        Host {
            hostname: own,
            os: std::env::consts::OS,
        },
    )
}
