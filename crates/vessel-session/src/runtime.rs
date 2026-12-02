//! [`SessionRuntime`]: starts sessions and keeps their handles.
//!
//! Divided by what each part does: `launch` starts a new session of
//! either mode from its spec, `agent` starts and moves a structured
//! session's agent (and probes one), `parts` builds what every session
//! shares with its handles and registers it; this module holds the map of
//! handles and its lifetime.

mod admission;
pub use admission::LaunchAdmission;
mod agent;
pub use agent::ProbeChoices;
mod claims;
mod drivers;
mod launch;
mod parts;
mod prepared;
pub use prepared::PreparedRuntime;
mod preparation;
mod preparation_gate;
pub use preparation_gate::{
    PreparationAdmission, PreparationCancellation, PreparationEffect, PreparationGate,
    PreparationRefusal,
};
#[cfg(test)]
mod private_dir;
#[cfg(test)]
mod registration;
mod reload;
mod saved_history;

mod diagnostics;

use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, PoisonError, RwLock};
use std::time::Duration;

use tokio::sync::{mpsc, watch};
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use vessel_proto::settings::AppendSystemPrompt;
use vessel_proto::{SessionId, SessionInfo};

pub(crate) use agent::AgentCommand;
pub(crate) use claims::Claim;
pub use launch::{ForkStart, LaunchOptions};
pub(crate) use parts::{ActorStart, Begin};

use crate::attachments::AttachmentLoader;
use crate::config::RuntimeConfig;
use crate::error::{RemoveError, SessionError};
use crate::handle::SessionHandle;

/// Runs every session of one node.
///
/// [Decision Log]
/// - Purpose: `get` and `list` are synchronous (the plan's R6 API), so the
///   set of sessions must be readable without a round trip to a task.
/// - Alternatives: a registry actor (every `get` becomes async, for a map
///   that changes only on create); a concurrent map crate (a dependency for
///   one map).
/// - Choice: a `std` `RwLock` over a map of handles. It is not a shared
///   mutable "god object": it only maps ids to handles, entries are added
///   once and removed once, all session state stays inside each session's
///   actor, and the lock is never held across `.await`. A caller-chosen id
///   is reserved in `starting` from that check until the session is in the
///   map (or creation has failed), so two creations cannot both pass it.
/// - Lifetime: an ended session stays in the map (and keeps its ring, up to
///   `ring_capacity` records) until its owner calls [`remove`](Self::remove);
///   `list` reports it until then, as the plan requires. The node removes a
///   session once its log is persisted, after which the store serves it.
///   The runtime does not evict on its own: it cannot know when the store
///   has everything.
#[derive(Debug)]
pub struct SessionRuntime {
    config: RuntimeConfig,
    shutdown: CancellationToken,
    admission: Option<CancellationToken>,
    #[cfg(test)]
    lookup_gate: admission::tests::LookupGateSlot,
    tasks: TaskTracker,
    sessions: RwLock<HashMap<SessionId, SessionHandle>>,
    /// Ids of sessions being created: taken when the id is checked and
    /// released once the session is in `sessions` (or its creation
    /// failed), so two creations with one id cannot both pass the check.
    starting: Mutex<HashSet<SessionId>>,
    /// The node's attachment loader (protocol 10), which every structured
    /// session asks for its prompts' attachments.
    attachments: Option<AttachmentLoader>,
    /// How long an idle structured session runs before its agent is
    /// parked, as the node now says (protocol 12, ADR 0038): every actor
    /// follows it, so a change applies to live sessions at once.
    park_after: watch::Sender<Option<Duration>>,
    /// Conversations sessions are starting on (protocol 17, `claims`).
    claims: Arc<claims::Claims>,
    /// Which protocol drives each agent's new sessions (protocol 18,
    /// `drivers`).
    drivers: drivers::Drivers,
    restart_journal: bool,
    /// The host policy read at each physical spawn, including a parked wake.
    append_system_prompt: watch::Sender<Option<AppendSystemPrompt>>,
    #[cfg(test)]
    before_registration: registration::RegistrationGate,
    #[cfg(test)]
    version_control: Arc<drivers::version::VersionControl>,
}

/// An id held for a session being created; released when dropped.
struct Reserved<'runtime> {
    starting: &'runtime Mutex<HashSet<SessionId>>,
    id: SessionId,
}

impl Drop for Reserved<'_> {
    fn drop(&mut self) {
        let _released = self
            .starting
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(&self.id);
    }
}

/// A session that was just started.
#[derive(Debug)]
pub struct Created {
    /// The row's seed, captured before its actor can publish. Persistence must
    /// use this instead of a late handle snapshot: an advanced current map
    /// cannot seed an empty log. Boxed to keep startup futures small.
    pub initial: Box<SessionInfo>,
    /// The session.
    pub handle: SessionHandle,
    /// Public records and enabled internal commit barriers, in order.
    /// The node must persist records and acknowledge barriers through its
    /// store. Bounded: if the node stops draining, the session applies
    /// backpressure (its output pump pauses) rather than dropping records.
    /// Closes after the final status record. The records are shared with
    /// the ring and live followers, not copies.
    pub durable: mpsc::Receiver<crate::JournalEntry>,
}

impl SessionRuntime {
    /// A runtime whose sessions all stop when `shutdown` is cancelled.
    #[must_use]
    pub fn new(config: RuntimeConfig, shutdown: CancellationToken) -> Self {
        let (park_after, _) = watch::channel(config.park_after);
        let (append_system_prompt, _) = watch::channel(None);
        Self {
            config,
            shutdown,
            admission: None,
            #[cfg(test)]
            lookup_gate: admission::tests::LookupGateSlot::default(),
            tasks: TaskTracker::new(),
            sessions: RwLock::new(HashMap::new()),
            starting: Mutex::new(HashSet::new()),
            attachments: None,
            park_after,
            claims: Arc::new(claims::Claims::default()),
            drivers: drivers::Drivers::default(),
            restart_journal: false,
            append_system_prompt,
            #[cfg(test)]
            before_registration: registration::RegistrationGate::default(),
            #[cfg(test)]
            version_control: Arc::new(drivers::version::VersionControl::default()),
        }
    }

    /// Publish the host's kept supplement for future physical launches.
    pub fn set_append_system_prompt(&self, prompt: Option<AppendSystemPrompt>) {
        let _previous = self.append_system_prompt.send_replace(prompt);
    }

    pub(crate) fn append_prompt_setting(&self) -> watch::Receiver<Option<AppendSystemPrompt>> {
        self.append_system_prompt.subscribe()
    }

    /// Freeze new launches at node stop while actors stay alive for settings
    /// settlement. This observes the existing stop source, never creates one.
    #[must_use]
    pub fn with_admission(mut self, node_stop: CancellationToken) -> Self {
        self.admission = Some(node_stop);
        self
    }

    /// Give blocking preparation the same live close sources as actual spawn.
    /// A successful check is only liveness, never caller/permission authority.
    #[must_use]
    pub fn launch_admission(&self) -> LaunchAdmission {
        LaunchAdmission::new(self.shutdown.clone(), self.admission.clone())
    }

    /// Send ordered recovery checkpoints to the node's durable journal.
    /// The node must commit and acknowledge each checkpoint.
    #[must_use]
    pub fn with_restart_journal(mut self) -> Self {
        self.restart_journal = true;
        self
    }

    /// The account the agents run as: its home and their home variables.
    /// The node reads it to find where each agent keeps its configuration
    /// (ADR 0089's terminal agent hooks), as the agents it starts see it.
    #[must_use]
    pub const fn harness_env(&self) -> &vessel_harness::HarnessEnv {
        &self.config.harness_env
    }

    /// How long an idle structured session runs before its agent is
    /// parked; `None` never parks (protocol 12).
    #[must_use]
    pub fn park_after(&self) -> Option<Duration> {
        *self.park_after.borrow()
    }

    /// Change [`park_after`](Self::park_after) for every structured
    /// session, live ones included: each re-arms its idle timer from its
    /// last activity, so one idle for longer than a new, shorter time is
    /// parked at once. Off disarms the timers; parked sessions stay parked
    /// until something wakes them.
    pub fn set_park_after(&self, after: Option<Duration>) {
        let _before = self.park_after.send_replace(after);
    }

    /// The setting, for a new actor to follow.
    pub(crate) fn park_setting(&self) -> watch::Receiver<Option<Duration>> {
        self.park_after.subscribe()
    }

    /// Structured sessions load their prompts' attachments through
    /// `loader` (protocol 10, ADR 0025). Without one, a prompt naming an
    /// attachment is refused.
    #[must_use]
    pub fn with_attachments(mut self, loader: AttachmentLoader) -> Self {
        self.attachments = Some(loader);
        self
    }

    /// A token that keeps [`shutdown`](Self::shutdown) waiting while a
    /// session is being started.
    pub(crate) fn tasks_token(&self) -> tokio_util::task::task_tracker::TaskTrackerToken {
        self.tasks.token()
    }

    /// How long an agent's handshake may take.
    pub(crate) const fn handshake_timeout(&self) -> Duration {
        self.config.agent_handshake_timeout
    }

    /// The node's private directory a session's launches carry
    /// (`RuntimeConfig::private_dir`).
    pub(crate) fn private_dir(&self) -> Option<std::path::PathBuf> {
        self.config.private_dir.clone()
    }

    /// Hold `id` for a session being created, unless a session has it or
    /// another creation holds it.
    fn reserve(&self, id: SessionId) -> Result<Reserved<'_>, SessionError> {
        let mut starting = self.starting.lock().unwrap_or_else(PoisonError::into_inner);
        if self.get(id).is_some() || !starting.insert(id) {
            return Err(SessionError::DuplicateId(id));
        }
        Ok(Reserved {
            starting: &self.starting,
            id,
        })
    }

    /// A session of this run, live or ended (until [`remove`](Self::remove)d).
    #[must_use]
    pub fn get(&self, id: SessionId) -> Option<SessionHandle> {
        self.sessions
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .get(&id)
            .cloned()
    }

    /// The process ids of this run's live sessions' programs, each with
    /// its session: the roots of the trees whose listening ports the node
    /// reports (protocol 11, ADR 0031).
    #[must_use]
    pub fn pids(&self) -> Vec<(u32, SessionId)> {
        self.sessions
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .values()
            .filter_map(|handle| Some((handle.pid()?, handle.id())))
            .collect()
    }

    /// Every session of this run, live and ended (until removed), newest
    /// first.
    #[must_use]
    pub fn list(&self) -> Vec<SessionInfo> {
        let mut infos: Vec<SessionInfo> = self
            .sessions
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .values()
            .map(SessionHandle::info)
            .collect();
        infos.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        infos
    }

    /// Forget an ended session: the runtime drops its handle, so the
    /// session's ring, input path and remaining state are freed once the
    /// last other holder lets go. Returns the session's final info.
    ///
    /// Legal only once the session has ended, meaning its actor published
    /// the final status and closed the ring and the durable channel (no
    /// record can follow). The node calls it when its persistence task has
    /// drained the durable channel to its end, which implies that, or after
    /// [`SessionHandle::ended`] otherwise; from then on the session exists
    /// only in the store.
    ///
    /// Afterwards [`get`](Self::get) returns `None` and [`list`](Self::list)
    /// leaves the session out. Nothing else changes for anyone already
    /// holding it:
    /// - other `SessionHandle` clones stay valid: `info` returns the final
    ///   info, `send` fails with
    ///   [`SessionError::Ended`](crate::SessionError::Ended), `kill` does
    ///   nothing, and `follow` still serves the ring (with a receiver that
    ///   is already closed);
    /// - live followers already have every record up to the final status
    ///   and then see `Closed`, exactly as without the removal.
    ///
    /// # Errors
    /// [`RemoveError::NotFound`] for an unknown or already removed id, and
    /// [`RemoveError::Running`] while the session can still publish records
    /// (nothing is removed).
    pub fn remove(&self, id: SessionId) -> Result<SessionInfo, RemoveError> {
        // Checked and removed under one write lock, so a concurrent call
        // cannot remove it in between. Lock order: the map, then the
        // session's ring (nothing takes them the other way round).
        let removed = match self
            .sessions
            .write()
            .unwrap_or_else(PoisonError::into_inner)
            .entry(id)
        {
            Entry::Occupied(entry) if entry.get().is_ended() => entry.remove(),
            Entry::Occupied(_) => return Err(RemoveError::Running(id)),
            Entry::Vacant(_) => return Err(RemoveError::NotFound(id)),
        };
        // Ended, so it held no conversation for the live check already.
        self.release(id);
        tracing::debug!(session = %id, "session removed from the runtime");
        Ok(removed.info())
    }

    /// Kill everything and wait until every session published its final
    /// status (`Interrupted` for sessions that were still running) and
    /// closed its durable channel. The node must keep draining durable
    /// channels while this runs.
    pub async fn shutdown(&self) {
        self.shutdown.cancel();
        let _ = self.tasks.close();
        self.tasks.wait().await;
    }
}

impl SessionRuntime {
    /// The local account store chosen by the same environment as launch.
    /// An unavailable account is left unbound by the node.
    #[must_use]
    pub fn provider_history_home(
        &self,
        spec: &vessel_proto::SessionSpec,
        profile: Option<&vessel_harness::Profile>,
    ) -> Option<std::path::PathBuf> {
        if !matches!(&spec.mode, vessel_proto::SessionMode::Structured { .. })
            || !vessel_harness::supports_saved_messages(&spec.harness)
        {
            return None;
        }
        match profile {
            Some(profile) => self.config.harness_env.saved_history_home(profile),
            None => self
                .config
                .harness_env
                .saved_history_home(&vessel_harness::Profile::default_of(&spec.harness).ok()?),
        }
    }
}
