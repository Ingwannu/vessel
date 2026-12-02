//! Agent directory and conversation history of one authenticated Paseo host.

mod history;
mod wire;

use std::{
    collections::{HashMap, HashSet},
    time::Duration,
};

use serde_json::{Value, from_value, json};
use tokio::{
    runtime::Handle,
    sync::{broadcast, mpsc, watch},
    time::{Instant, sleep, sleep_until},
};

use self::{
    history::{Direction, History},
    wire::{DirectoryPage, DirectoryUpdate, TimelineSubscription, payload},
};
use super::transport::{PaseoClient, PaseoConnection, PaseoEvent, PaseoGeneration};

pub use history::Timeline;
pub use wire::AgentError as Error;
pub use wire::{
    Agent, AgentError, AgentPlacement, Entry, Item, ProjectCheckout, ProjectPlacement, Status,
    Todo, ToolDetail, fetch_agent,
};

const RETRY: Duration = Duration::from_secs(2);
const LIVE_BATCH: Duration = Duration::from_millis(40);

/// Directory and timeline events all originate from this feed's single host.
#[derive(Debug)]
pub enum Update {
    /// The directory and activity are no longer fresh. Existing history may stay visible.
    Offline,
    /// Initial or restored directory as observed on this connection.
    Directory {
        /// Authenticated connection which supplied this snapshot.
        generation: PaseoGeneration,
        /// Active agents across the host, including currently unselected workspaces.
        agents: Vec<Agent>,
    },
    /// A directory record was created or changed.
    Upsert {
        /// Authenticated source connection.
        generation: PaseoGeneration,
        /// Latest single-agent state.
        agent: Agent,
    },
    /// A record left the active directory.
    Remove {
        /// Authenticated source connection.
        generation: PaseoGeneration,
        /// Agent that was removed.
        agent_id: String,
    },
    /// The selected agent's current chronological rows.
    Timeline {
        /// Authenticated source connection.
        generation: PaseoGeneration,
        /// Selected agent ID for the reply.
        agent_id: String,
        /// The current loaded window after merging the new page.
        history: Timeline,
    },
    /// A connected daemon responded with a failure while opening the history.
    TimelineUnavailable {
        /// Authenticated source connection.
        generation: PaseoGeneration,
        /// Agent that could not be read.
        agent_id: String,
    },
}

/// Window-scoped controls. Dropping these releases the connection's observation owners.
#[derive(Debug)]
pub struct Feed {
    selected: watch::Sender<Option<String>>,
    reads: mpsc::Sender<ReadRequest>,
}

#[derive(Debug)]
struct ReadRequest {
    agent_id: String,
    direction: Direction,
}

impl Feed {
    /// Start the directory and selected-timeline actor on the link runtime.
    #[must_use]
    pub fn start(client: PaseoClient, runtime: &Handle) -> (Self, mpsc::Receiver<Update>) {
        let (selected, selection) = watch::channel(None);
        let (reads, requests) = mpsc::channel(1);
        let (updates, receiver) = mpsc::channel(128);
        let _worker = runtime.spawn(Worker::new(client, selection, requests, updates).run());
        (Self { selected, reads }, receiver)
    }

    /// Change the desired timeline owner, coalescing rapid navigation.
    pub fn select(&self, agent_id: Option<String>) {
        let _changed = self.selected.send_if_modified(|selected| {
            if *selected == agent_id {
                return false;
            }
            *selected = agent_id;
            true
        });
    }

    /// Request the page before this agent's current first cursor.
    #[must_use]
    pub fn older(&self, agent_id: String) -> bool {
        self.reads
            .try_send(ReadRequest {
                agent_id,
                direction: Direction::Before,
            })
            .is_ok()
    }

    /// Retry the current history read without discarding already visible pages.
    #[must_use]
    pub fn retry(&self, agent_id: String) -> bool {
        self.reads
            .try_send(ReadRequest {
                agent_id,
                direction: Direction::After,
            })
            .is_ok()
    }
}

struct Worker {
    client: PaseoClient,
    connection: watch::Receiver<PaseoConnection>,
    selection: watch::Receiver<Option<String>>,
    reads: mpsc::Receiver<ReadRequest>,
    updates: mpsc::Sender<Update>,
    history: History,
    agent: Option<String>,
}

#[derive(Default)]
struct Owners {
    directory: Option<String>,
    timeline: Option<String>,
}

impl Worker {
    fn new(
        client: PaseoClient,
        selection: watch::Receiver<Option<String>>,
        reads: mpsc::Receiver<ReadRequest>,
        updates: mpsc::Sender<Update>,
    ) -> Self {
        Self {
            connection: client.connection(),
            client,
            selection,
            reads,
            updates,
            history: History::default(),
            agent: None,
        }
    }

    async fn run(mut self) {
        while !self.updates.is_closed() {
            let generation = match &*self.connection.borrow_and_update() {
                PaseoConnection::Connected { generation, .. } => Some(*generation),
                PaseoConnection::Connecting | PaseoConnection::Disconnected { .. } => None,
            };
            let Some(generation) = generation else {
                tokio::select! {
                    () = self.updates.closed() => break,
                    next = self.connection.changed() => if next.is_err() { break; },
                }
                continue;
            };
            let mut owners = Owners::default();
            let result = self.observe(generation, &mut owners).await;
            if !self.updates.is_closed() {
                let _delivered = self.updates.send(Update::Offline).await;
            }
            release(&self.client, generation, owners.timeline.take()).await;
            release(&self.client, generation, owners.directory.take()).await;
            if result.is_err() {
                tokio::select! {
                    () = self.updates.closed() => break,
                    _next = self.connection.changed() => {},
                    () = sleep(RETRY) => {},
                }
            }
        }
    }

    async fn observe(
        &mut self,
        generation: PaseoGeneration,
        owners: &mut Owners,
    ) -> Result<(), AgentError> {
        // A row emitted before its snapshot reply still belongs to this receiver.
        let mut events = self.client.subscribe();
        let agents = self.read_directory(generation, owners).await?;
        if self
            .updates
            .send(Update::Directory { generation, agents })
            .await
            .is_err()
        {
            return Ok(());
        }
        let mut live_read: Option<Instant> = None;
        loop {
            let desired = self.selection.borrow_and_update().clone();
            let switched = self.agent != desired;
            if switched {
                release(&self.client, generation, owners.timeline.take()).await;
                self.agent = desired;
                self.history = History::default();
                live_read = None;
            }
            if owners.timeline.is_none()
                && let Some(agent) = self.agent.as_deref()
            {
                let reply: TimelineSubscription = payload(self.client.request_on(
                    generation,
                    json!({ "type": "agent.timeline.set_subscription.request", "agentIds": [agent] }),
                    "agent.timeline.set_subscription.response",
                ).await?)?;
                owners.timeline = Some(reply.subscription_id);
                if reply.agent_ids.as_slice() != [agent] {
                    return Err(AgentError::Protocol(
                        "timeline observation returned a different agent",
                    ));
                }
                // Attach before reading history. Cursor reads still happen after reconnect,
                // since the new WS subscribed only to future messages.
                self.read_timeline(
                    generation,
                    if switched {
                        Direction::Tail
                    } else {
                        Direction::After
                    },
                )
                .await;
            }
            let deadline = live_read.unwrap_or_else(Instant::now);
            tokio::select! {
                () = self.updates.closed() => return Ok(()),
                change = self.connection.changed() => {
                    if change.is_err() { return Ok(()); }
                    if !matches!(&*self.connection.borrow_and_update(), PaseoConnection::Connected { generation: current, .. } if *current == generation) {
                        return Ok(());
                    }
                }
                change = self.selection.changed() => if change.is_err() { return Ok(()); },
                read = self.reads.recv() => {
                    if let Some(read) = read {
                        if self.agent.as_ref() == Some(&read.agent_id) && owners.timeline.is_some() {
                            self.read_timeline(generation, read.direction).await;
                        }
                    } else {
                        return Ok(());
                    }
                }
                () = sleep_until(deadline), if live_read.is_some() => {
                    live_read = None;
                    self.read_timeline(generation, Direction::After).await;
                }
                event = events.recv() => match event {
                    Ok(PaseoEvent::Session { generation: source, message }) if source == generation => {
                        if self.event(generation, owners, &message).await? && live_read.is_none() {
                            live_read = Some(Instant::now().checked_add(LIVE_BATCH).unwrap_or_else(Instant::now));
                        }
                    }
                    Err(broadcast::error::RecvError::Closed) => return Ok(()),
                    Err(broadcast::error::RecvError::Lagged(_)) => return Err(AgentError::Lagged),
                    Ok(PaseoEvent::Session { .. } | PaseoEvent::Binary { .. }) => {},
                },
            }
        }
    }

    async fn read_directory(
        &self,
        generation: PaseoGeneration,
        owners: &mut Owners,
    ) -> Result<Vec<Agent>, AgentError> {
        let mut seen = HashSet::new();
        let mut all = HashMap::new();
        let mut cursor = None;
        loop {
            // Creation time stays fixed during pagination while running agents update.
            // Keep the default visibility and use the workspace IDs from each entry.
            let mut request = json!({
                "type": "fetch_agents_request",
                "sort": [{ "key": "created_at", "direction": "desc" }],
                "page": { "limit": 200 },
            });
            if let Some(cursor) = cursor {
                if let Some(page) = request.get_mut("page").and_then(Value::as_object_mut) {
                    let _previous = page.insert("cursor".to_owned(), Value::String(cursor));
                }
            } else if let Some(request) = request.as_object_mut() {
                let _previous = request.insert("subscribe".to_owned(), json!({}));
            }
            let reply: DirectoryPage = payload(
                self.client
                    .request_on(generation, request, "fetch_agents_response")
                    .await?,
            )?;
            if owners.directory.is_none() {
                owners.directory = Some(
                    reply
                        .subscription_id
                        .ok_or(AgentError::Protocol("missing directory subscription ID"))?,
                );
            }
            all.extend(
                reply
                    .entries
                    .into_iter()
                    .map(|entry| (entry.agent.id.clone(), entry.agent)),
            );
            let Some(next) = reply.page_info.next_cursor else {
                return Ok(all.into_values().collect());
            };
            if !seen.insert(next.clone()) {
                return Err(AgentError::Protocol("the directory cursor repeated"));
            }
            cursor = Some(next);
        }
    }

    async fn event(
        &self,
        generation: PaseoGeneration,
        owners: &Owners,
        message: &Value,
    ) -> Result<bool, AgentError> {
        let Some(data) = message.get("payload") else {
            return Ok(false);
        };
        let Some(subscription) = data.get("subscriptionId").and_then(Value::as_str) else {
            return Ok(false);
        };
        match message.get("type").and_then(Value::as_str) {
            Some("agent_update") if Some(subscription) == owners.directory.as_deref() => {
                let update = match from_value::<DirectoryUpdate>(data.clone())? {
                    DirectoryUpdate::Upsert { agent } => Update::Upsert { generation, agent },
                    DirectoryUpdate::Remove { agent_id } => Update::Remove {
                        generation,
                        agent_id,
                    },
                };
                let _delivered = self.updates.send(update).await;
                Ok(false)
            }
            Some("agent_stream" | "agent.timeline.replacement")
                if Some(subscription) == owners.timeline.as_deref() =>
            {
                let source_agent = data.get("agentId").and_then(Value::as_str);
                Ok(source_agent.is_some() && source_agent == self.agent.as_deref())
            }
            _ => Ok(false),
        }
    }

    async fn read_timeline(&mut self, generation: PaseoGeneration, direction: Direction) {
        if let Some(agent) = self.agent.as_deref() {
            let updated = self
                .history
                .read(&self.client, generation, agent, direction)
                .await;
            let agent_id = agent.to_owned();
            let update = match updated {
                Ok(history) => Update::Timeline {
                    generation,
                    agent_id,
                    history,
                },
                Err(_) => Update::TimelineUnavailable {
                    generation,
                    agent_id,
                },
            };
            let _delivered = self.updates.send(update).await;
        }
    }
}

async fn release(client: &PaseoClient, generation: PaseoGeneration, owner: Option<String>) {
    if let Some(owner) = owner {
        let _released = client
            .request_on(
                generation,
                json!({
                    "type": "subscription.release.request",
                    "subscriptionId": owner,
                }),
                "subscription.release.response",
            )
            .await;
    }
}
