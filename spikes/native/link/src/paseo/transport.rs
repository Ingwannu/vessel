//! Native Paseo session transport. JSON crosses here because the wire has an
//! open set of session kinds, decoded into domain types by their link owners.

mod actor;
mod command;
mod config;
mod route;
mod wire;

use std::sync::Arc;
use std::time::Duration;

use bytes::Bytes;
use serde_json::Value;
use tokio::runtime::Handle;
use tokio::sync::{Notify, Semaphore, broadcast, mpsc, oneshot, watch};

pub(super) use config::server_id as validated_server_id;
pub use config::{LOCAL_PORT, PaseoAuth, PaseoConfig};

const COMMANDS: usize = 32;
const EVENTS: usize = 64;
// One reserved close per route, matching the daemon's per-source route limit.
const ROUTES: usize = 32;
const QUEUED_BYTES: usize = 128 * 1024 * 1024;
const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);

/// Identifies one authenticated connection within a client and its clones.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct PaseoGeneration(u64);

impl PaseoGeneration {
    /// For recording the generation that supplied a UI snapshot.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}

/// Daemon identity from `status.server_info` after validation against the target.
#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PaseoServer {
    /// Stable ID used to select this daemon.
    pub server_id: String,
    /// Display name supplied by the daemon.
    pub hostname: String,
    /// Daemon application version, not the WebSocket protocol version.
    pub version: String,
    /// Negotiated API features consumed by native domains.
    #[serde(default)]
    pub features: PaseoFeatures,
}

/// Feature flags the native domains use to select the daemon's wire shape.
#[expect(
    clippy::struct_excessive_bools,
    reason = "Paseo advertises independent feature bits and domains consume them independently"
)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PaseoFeatures {
    /// The daemon supports streamed reports from individual usage sources.
    pub usage_sources: bool,
    /// The daemon exposes its usage polling setting.
    pub usage_setting: bool,
    /// The daemon supports plugin notifications.
    pub plugin_notifications: bool,
    /// The daemon proxies its configured reviewed plugin registry.
    pub plugin_registry: bool,
    /// The daemon accepts managed plugin sources and registry IDs.
    pub plugin_source_installation: bool,
    /// The daemon enables registered plugin settings RPCs.
    pub plugin_settings: bool,
    /// The daemon exposes filesystem entry operations (create, rename and delete).
    pub fs_entry_ops: bool,
    /// The daemon implements its status and device-offer request API.
    pub daemon_status_rpc: bool,
    /// The daemon can change its relay configuration through the live API.
    pub relay_config: bool,
}

/// Last known connection state. Consumers re-establish subscriptions on a new generation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PaseoConnection {
    /// Resolving a target, opening its socket, or waiting for its hello response.
    Connecting,
    /// Authenticated and bound to the selected daemon.
    Connected {
        /// Lifetime of requests, streams and terminal slots.
        generation: PaseoGeneration,
        /// Validated daemon status.
        server: Arc<PaseoServer>,
    },
    /// A failed connection or an established connection that ended.
    Disconnected {
        /// Connection that ended, when there was an established connection.
        generation: Option<PaseoGeneration>,
        /// Safe reason to show in the UI.
        error: PaseoError,
    },
}

/// One accepted frame, in wire order. Payloads stay out of diagnostic output.
#[derive(Clone)]
pub enum PaseoEvent {
    /// Session push or RPC response, including matched responses.
    Session {
        /// Source connection.
        generation: PaseoGeneration,
        /// Full inner message for the domain decoder.
        message: Arc<Value>,
    },
    /// Original binary frame, including its protocol-specific header.
    Binary {
        /// Source connection.
        generation: PaseoGeneration,
        /// Terminal, file, diff, plugin or host route bytes.
        bytes: Bytes,
    },
}

impl std::fmt::Debug for PaseoEvent {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PaseoEvent")
            .field("generation", &self.generation())
            .finish_non_exhaustive()
    }
}

impl PaseoEvent {
    /// Lets a receiver discard frames from an earlier generation.
    #[must_use]
    pub const fn generation(&self) -> PaseoGeneration {
        match self {
            Self::Session { generation, .. } | Self::Binary { generation, .. } => *generation,
        }
    }
}

/// Safe transport failures. Peer-controlled reasons and serialized frames can contain secrets.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum PaseoError {
    /// URL, trust policy, or expected ID is invalid.
    #[error("Invalid or untrusted Paseo endpoint")]
    InvalidTarget,
    /// The selected local home has no usable `server-id` yet.
    #[error("Paseo daemon identity is unavailable")]
    IdentityUnavailable,
    /// Server info differed from the selected daemon's pinned identity.
    #[error("Paseo daemon identity did not match the selected host")]
    IdentityMismatch,
    /// Socket establishment or hello could not complete.
    #[error("Could not connect to the Paseo daemon")]
    ConnectFailed,
    /// The daemon requests a password.
    #[error("Paseo daemon requires authentication")]
    PasswordRequired,
    /// The daemon rejected the supplied password or local credential.
    #[error("Paseo daemon rejected the credential")]
    CredentialRejected,
    /// Hello protocol version differs.
    #[error("Incompatible Paseo WebSocket protocol")]
    IncompatibleProtocol,
    /// A frame failed transport-level validation.
    #[error("Invalid Paseo protocol message")]
    Protocol,
    /// A daemon `rpc_error` carried this request's ID.
    #[error("Paseo daemon refused the request")]
    Refused,
    /// Relay enable is controlled by the daemon's launch configuration.
    #[error("Relay is controlled by a daemon launch override")]
    RelayLaunchOverride,
    /// Relay enable rejected the configured endpoint.
    #[error("Invalid host:port in the selected host's relay configuration")]
    RelayEndpointInvalid,
    /// The daemon specifically refused due to access permissions.
    #[error("Paseo daemon denied permission")]
    PermissionDenied,
    /// The managing daemon could not reach the selected routed host.
    #[error("The selected Paseo host is offline")]
    HostOffline,
    /// No authenticated generation currently takes requests.
    #[error("Paseo connection is unavailable")]
    Disconnected,
    /// The command was associated with a different connection.
    #[error("Paseo connection changed before the command was sent")]
    StaleGeneration,
    /// The bounded queue or pending request budget was exhausted.
    #[error("Paseo transport is busy")]
    Busy,
    /// The payload exceeds the applicable carrier's message limit.
    #[error("Paseo transport message is too large")]
    FrameTooLarge,
    /// The daemon did not acknowledge a submitted request by its deadline.
    #[error("Paseo request timed out and its outcome is unknown")]
    RequestTimeout,
    /// The connection ended after a send could have reached the daemon.
    #[error("Paseo connection was lost and the command outcome is unknown")]
    OutcomeUnknown,
    /// The consuming stream fell behind the capacity of the event queue.
    #[error("Paseo event stream lagged and needs a new snapshot")]
    EventLagged,
}

/// Cloneable handle backed by one Tokio actor. Caller futures have no Tokio reactor dependency.
#[derive(Clone, Debug)]
pub struct PaseoClient {
    commands: mpsc::Sender<command::Command>,
    cleanup: mpsc::Sender<command::Cleanup>,
    budget: Arc<Semaphore>,
    retry: Arc<Notify>,
    events: broadcast::Sender<PaseoEvent>,
    state: watch::Receiver<PaseoConnection>,
}

impl PaseoClient {
    /// Begin connecting on the native shell's runtime. Keep the runtime alive with the shell.
    #[must_use]
    pub fn start(config: PaseoConfig, runtime: &Handle) -> Self {
        Self::spawn(actor::Target::Physical(config), runtime)
    }

    /// Open a separate Paseo session to a host trusted by this managing daemon.
    ///
    /// # Errors
    /// Returns [`PaseoError::InvalidTarget`] for an invalid expected ID.
    pub fn routed(&self, expected_server_id: &str, runtime: &Handle) -> Result<Self, PaseoError> {
        let expected = config::server_id(expected_server_id)?;
        if let PaseoConnection::Connected { server, .. } = &*self.state.borrow()
            && server.server_id == expected
        {
            return Ok(self.clone());
        }
        Ok(Self::spawn(
            actor::Target::Routed {
                origin: self.clone(),
                expected,
            },
            runtime,
        ))
    }

    fn spawn(target: actor::Target, runtime: &Handle) -> Self {
        let (commands, receiver) = mpsc::channel(COMMANDS);
        let (cleanup, cleanup_receiver) = mpsc::channel(ROUTES);
        let (events, _) = broadcast::channel(EVENTS);
        let (state, watcher) = watch::channel(PaseoConnection::Connecting);
        let retry = Arc::new(Notify::new());
        drop(runtime.spawn(actor::run(
            target,
            receiver,
            cleanup_receiver,
            events.clone(),
            state,
            Arc::clone(&retry),
        )));
        Self {
            commands,
            cleanup,
            budget: Arc::new(Semaphore::new(QUEUED_BYTES)),
            retry,
            events,
            state: watcher,
        }
    }

    /// Wake the normal reconnect backoff after a user explicitly requests retry.
    /// Identity or protocol rejection still requires a new trusted connection.
    pub fn retry_now(&self) {
        if matches!(&*self.state.borrow(), PaseoConnection::Disconnected { .. }) {
            self.retry.notify_one();
        }
    }

    /// Observe connection state even when no session events arrive.
    #[must_use]
    pub fn connection(&self) -> watch::Receiver<PaseoConnection> {
        self.state.clone()
    }

    /// Subscribe before submitting a stream operation so its first frames are observable.
    /// A lagged receiver must resnapshot its domain and re-establish affected subscriptions.
    #[must_use]
    pub fn subscribe(&self) -> broadcast::Receiver<PaseoEvent> {
        self.events.subscribe()
    }

    /// Wait for admission on the current attempt.
    ///
    /// # Errors
    /// Returns the current attempt's typed failure or a stopped actor.
    pub async fn wait_connected(&self) -> Result<PaseoGeneration, PaseoError> {
        let mut state = self.connection();
        loop {
            if state.has_changed().is_err() {
                return Err(PaseoError::Disconnected);
            }
            match &*state.borrow_and_update() {
                PaseoConnection::Connecting => {}
                PaseoConnection::Connected { generation, .. } => return Ok(*generation),
                PaseoConnection::Disconnected { error, .. } => return Err(*error),
            }
            state
                .changed()
                .await
                .map_err(|_redacted| PaseoError::Disconnected)?;
        }
    }

    /// Send an ordinary request with a fresh top-level ID and await its complete inner reply.
    ///
    /// # Errors
    /// Returns typed transport, timeout, and refusal failures. Requests are never replayed.
    pub async fn request(&self, message: Value, response_type: &str) -> Result<Value, PaseoError> {
        self.request_on(self.generation()?, message, response_type)
            .await
    }

    /// Request on the generation that supplied the caller's data or subscription.
    ///
    /// # Errors
    /// Also refuses a stale generation before sending.
    pub async fn request_on(
        &self,
        generation: PaseoGeneration,
        message: Value,
        response_type: &str,
    ) -> Result<Value, PaseoError> {
        self.request_on_with_timeout(generation, message, response_type, REQUEST_TIMEOUT)
            .await
    }

    /// Use a domain's negotiated wait budget for a request whose daemon-side
    /// work can exceed an ordinary round trip. The transport never retries it.
    ///
    /// # Errors
    /// Same as [`Self::request_on`], with an unknown outcome after this deadline.
    pub async fn request_on_with_timeout(
        &self,
        generation: PaseoGeneration,
        mut message: Value,
        response_type: &str,
        timeout: Duration,
    ) -> Result<Value, PaseoError> {
        let request_id = uuid::Uuid::new_v4().to_string();
        let Some(object) = message.as_object_mut() else {
            return Err(PaseoError::Protocol);
        };
        drop(object.insert("requestId".to_owned(), Value::String(request_id.clone())));
        let frame = wire::session_frame(message)?;
        let (reply, result) = oneshot::channel();
        self.submit(
            generation,
            frame,
            command::Answer::Reply {
                request_id,
                response_type: response_type.to_owned(),
                timeout,
                reply,
            },
        )?;
        result
            .await
            .map_err(|_redacted| PaseoError::OutcomeUnknown)?
    }

    /// Send the exact inner message for an operation whose replies are pushes or streams.
    ///
    /// # Errors
    /// Same transport failures as [`Self::send_on`].
    pub async fn send(&self, message: Value) -> Result<(), PaseoError> {
        self.send_on(self.generation()?, message).await
    }

    /// Send an inner message on its original connection generation.
    ///
    /// # Errors
    /// Fails for invalid frames, queued capacity, stale generation, or connection loss.
    pub async fn send_on(
        &self,
        generation: PaseoGeneration,
        message: Value,
    ) -> Result<(), PaseoError> {
        self.send_frame(generation, wire::session_frame(message)?)
            .await
    }

    /// Write an original binary frame on the generation that assigned its slot or route.
    ///
    /// # Errors
    /// Uses the same generation and capacity checks as [`Self::send_on`].
    pub async fn send_binary(
        &self,
        generation: PaseoGeneration,
        bytes: Bytes,
    ) -> Result<(), PaseoError> {
        self.send_frame(generation, wire::Frame::Binary(bytes))
            .await
    }

    async fn send_frame(
        &self,
        generation: PaseoGeneration,
        frame: wire::Frame,
    ) -> Result<(), PaseoError> {
        let (reply, result) = oneshot::channel();
        self.submit(generation, frame, command::Answer::Sent(reply))?;
        result
            .await
            .map_err(|_redacted| PaseoError::OutcomeUnknown)?
    }

    fn submit(
        &self,
        generation: PaseoGeneration,
        frame: wire::Frame,
        answer: command::Answer,
    ) -> Result<(), PaseoError> {
        if generation != self.generation()? {
            return Err(PaseoError::StaleGeneration);
        }
        frame.check_size(wire::MAX_MESSAGE_BYTES)?;
        let permit = self.commands.try_reserve().map_err(|error| match error {
            mpsc::error::TrySendError::Full(()) => PaseoError::Busy,
            mpsc::error::TrySendError::Closed(()) => PaseoError::Disconnected,
        })?;
        let size = u32::try_from(frame.len()).map_err(|_redacted| PaseoError::FrameTooLarge)?;
        let budget = Arc::clone(&self.budget)
            .try_acquire_many_owned(size)
            .map_err(|_redacted| PaseoError::Busy)?;
        permit.send(command::Command {
            generation,
            frame,
            answer,
            budget,
        });
        Ok(())
    }

    fn generation(&self) -> Result<PaseoGeneration, PaseoError> {
        match &*self.state.borrow() {
            PaseoConnection::Connected { generation, .. } => Ok(*generation),
            PaseoConnection::Connecting => Err(PaseoError::Disconnected),
            PaseoConnection::Disconnected { error, .. } => Err(*error),
        }
    }
}
