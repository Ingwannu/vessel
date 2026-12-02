//! Owns one socket at a time and the request table scoped to that socket.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use serde_json::Value;
use tokio::sync::{Notify, broadcast, mpsc, oneshot, watch};
use tokio::time::{Instant, sleep, sleep_until, timeout};

use super::command::{Answer, Cleanup, Command};
use super::route::Route;
use super::wire::{self, Envelope, Frame, Physical};
use super::{
    COMMANDS, PaseoClient, PaseoConfig, PaseoConnection, PaseoError, PaseoEvent, PaseoGeneration,
    PaseoServer, REQUEST_TIMEOUT,
};

const FIRST_RETRY: Duration = Duration::from_millis(250);
const LAST_RETRY: Duration = Duration::from_secs(8);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(15);
const WRITE_TIMEOUT: Duration = Duration::from_secs(5);
// The V1 daemon expires a ping-claimed application socket after 45 seconds.
const HEARTBEAT_INTERVAL: Duration = Duration::from_secs(10);
const PROBE_TIMEOUT: Duration = Duration::from_secs(10);

pub(super) enum Target {
    Physical(PaseoConfig),
    Routed {
        origin: PaseoClient,
        expected: String,
    },
}

pub(super) async fn run(
    target: Target,
    mut commands: mpsc::Receiver<Command>,
    mut cleanup: mpsc::Receiver<Cleanup>,
    events: broadcast::Sender<PaseoEvent>,
    state: watch::Sender<PaseoConnection>,
    retry: Arc<Notify>,
) {
    // The daemon resumes an admitted client's session by clientId. The native
    // generation still changes so UI code cannot reuse socket-owned slots.
    let client_id = uuid::Uuid::new_v4().to_string();
    let mut generation = PaseoGeneration(0);
    let mut pinned = None::<String>;
    let mut backoff = FIRST_RETRY;
    loop {
        let opening = timeout(CONNECT_TIMEOUT, target.open(&client_id, pinned.as_deref()));
        let result = tokio::select! {
            () = reject_queued(&mut commands, &mut cleanup) => return,
            result = opening => result.unwrap_or(Err(PaseoError::ConnectFailed)),
        };
        let (ended, error) = match result {
            Ok((wire, server, hello_reply)) => {
                let _expected = pinned.get_or_insert_with(|| server.server_id.clone());
                generation = PaseoGeneration(generation.0.saturating_add(1));
                backoff = FIRST_RETRY;
                let mut active = Active::new(wire, generation, &events, &state);
                active.server_info(server);
                active.session_event(hello_reply);
                let Some(error) = active.drive(&mut commands, &mut cleanup).await else {
                    return;
                };
                drop(state.send_replace(PaseoConnection::Disconnected {
                    generation: Some(generation),
                    error,
                }));
                active.fail_waiters();
                (Some(generation), error)
            }
            Err(error) => (None, error),
        };
        if ended.is_none() {
            drop(state.send_replace(PaseoConnection::Disconnected {
                generation: ended,
                error,
            }));
        }
        if !target.retry(error) {
            reject_queued(&mut commands, &mut cleanup).await;
            return;
        }
        tokio::select! {
            () = reject_queued(&mut commands, &mut cleanup) => return,
            () = sleep(backoff) => {}
            () = retry.notified() => {}
        }
        backoff = backoff.saturating_mul(2).min(LAST_RETRY);
    }
}

async fn reject_queued(
    commands: &mut mpsc::Receiver<Command>,
    cleanup: &mut mpsc::Receiver<Cleanup>,
) {
    loop {
        tokio::select! {
            command = commands.recv() => {
                let Some(command) = command else { return };
                command.answer.fail(PaseoError::StaleGeneration);
            }
            Some(_) = cleanup.recv() => {}
        }
    }
}

enum Wire {
    Physical(Box<Physical>),
    Routed(Route),
}

impl Target {
    fn retry(&self, error: PaseoError) -> bool {
        match error {
            PaseoError::InvalidTarget
            | PaseoError::IdentityMismatch
            | PaseoError::IncompatibleProtocol => false,
            PaseoError::PasswordRequired | PaseoError::CredentialRejected => match self {
                Self::Physical(config) => config.accepts_rotated_credential(),
                Self::Routed { .. } => true,
            },
            PaseoError::IdentityUnavailable
            | PaseoError::ConnectFailed
            | PaseoError::Protocol
            | PaseoError::Refused
            | PaseoError::RelayLaunchOverride
            | PaseoError::RelayEndpointInvalid
            | PaseoError::PermissionDenied
            | PaseoError::HostOffline
            | PaseoError::Disconnected
            | PaseoError::StaleGeneration
            | PaseoError::Busy
            | PaseoError::FrameTooLarge
            | PaseoError::RequestTimeout
            | PaseoError::OutcomeUnknown
            | PaseoError::EventLagged => true,
        }
    }

    async fn open(
        &self,
        client_id: &str,
        pinned: Option<&str>,
    ) -> Result<(Wire, PaseoServer, Value), PaseoError> {
        let (mut wire, expected, auth) = match self {
            Self::Physical(config) => {
                let ready = config.prepare().await?;
                if pinned.is_some_and(|id| id != ready.expected) {
                    return Err(PaseoError::IdentityMismatch);
                }
                let physical = Physical::connect(&ready.url).await?;
                (
                    Wire::Physical(Box::new(physical)),
                    ready.expected,
                    ready.auth,
                )
            }
            Self::Routed { origin, expected } => {
                let route = Route::open(origin, expected).await?;
                (Wire::Routed(route), expected.clone(), None)
            }
        };
        wire.send(wire::hello(client_id, auth)?).await?;
        let (server, message) = wire.admission(&expected).await?;
        Ok((wire, server, message))
    }
}

impl Wire {
    async fn send(&mut self, frame: Frame) -> Result<(), PaseoError> {
        frame.check_size(wire::MAX_MESSAGE_BYTES)?;
        timeout(WRITE_TIMEOUT, async {
            match self {
                Self::Physical(wire) => wire.send(frame).await,
                Self::Routed(wire) => wire.send(frame).await,
            }
        })
        .await
        .unwrap_or(Err(PaseoError::Disconnected))
    }

    async fn receive(&mut self) -> Result<Frame, PaseoError> {
        match self {
            Self::Physical(wire) => wire.receive().await,
            Self::Routed(wire) => wire.receive().await,
        }
    }

    async fn admission(&mut self, expected: &str) -> Result<(PaseoServer, Value), PaseoError> {
        loop {
            let Frame::Text(text) = self.receive().await? else {
                return Err(PaseoError::Protocol);
            };
            match wire::envelope(&text)? {
                Envelope::Session { message } => {
                    if let Some(server) = wire::server_info(&message)? {
                        if server.server_id != expected {
                            return Err(PaseoError::IdentityMismatch);
                        }
                        return Ok((server, message));
                    }
                }
                Envelope::HelloRejected { reason } => return Err(reason.into()),
                Envelope::Pong | Envelope::Unknown => {}
            }
        }
    }
}

struct Waiter {
    response_type: String,
    deadline: Instant,
    reply: oneshot::Sender<Result<Value, PaseoError>>,
}

struct Active<'a> {
    wire: Wire,
    generation: PaseoGeneration,
    events: &'a broadcast::Sender<PaseoEvent>,
    state: &'a watch::Sender<PaseoConnection>,
    pending: HashMap<String, Waiter>,
    probe: Probe,
}

impl<'a> Active<'a> {
    fn new(
        wire: Wire,
        generation: PaseoGeneration,
        events: &'a broadcast::Sender<PaseoEvent>,
        state: &'a watch::Sender<PaseoConnection>,
    ) -> Self {
        Self {
            wire,
            generation,
            events,
            state,
            pending: HashMap::new(),
            probe: Probe::idle(),
        }
    }

    async fn drive(
        &mut self,
        commands: &mut mpsc::Receiver<Command>,
        cleanup: &mut mpsc::Receiver<Cleanup>,
    ) -> Option<PaseoError> {
        loop {
            let deadline = self
                .pending
                .values()
                .map(|waiter| waiter.deadline)
                .fold(self.probe.deadline(), Instant::min);
            let result = tokio::select! {
                command = commands.recv() => {
                    let command = command?;
                    self.apply(command).await
                }
                Some(close) = cleanup.recv() => {
                    if close.generation == self.generation {
                        self.wire.send(close.frame).await
                    } else {
                        Ok(())
                    }
                }
                frame = self.wire.receive() => frame.and_then(|frame| self.receive(frame)),
                () = sleep_until(deadline) => self.on_timer().await,
            };
            if let Err(error) = result {
                return Some(error);
            }
        }
    }

    async fn apply(&mut self, command: Command) -> Result<(), PaseoError> {
        let Command {
            generation,
            frame,
            answer,
            budget: _budget,
        } = command;
        if generation != self.generation {
            answer.fail(PaseoError::StaleGeneration);
            return Ok(());
        }
        if answer.is_closed() {
            return Ok(());
        }
        self.expire_waiters();
        if matches!(&answer, Answer::Reply { .. }) && self.pending.len() >= COMMANDS {
            answer.fail(PaseoError::Busy);
            return Ok(());
        }
        if let Err(error) = self.wire.send(frame).await {
            if matches!(error, PaseoError::FrameTooLarge | PaseoError::Busy) {
                answer.fail(error);
                return Ok(());
            }
            if error == PaseoError::StaleGeneration {
                answer.fail(error);
                return Err(PaseoError::Disconnected);
            }
            answer.fail(PaseoError::OutcomeUnknown);
            return Err(error);
        }
        match answer {
            Answer::Sent(reply) => {
                let _result = reply.send(Ok(()));
            }
            Answer::Reply {
                request_id,
                response_type,
                reply,
            } => {
                drop(self.pending.insert(
                    request_id,
                    Waiter {
                        response_type,
                        deadline: deadline_after(REQUEST_TIMEOUT),
                        reply,
                    },
                ));
            }
        }
        Ok(())
    }

    fn receive(&mut self, frame: Frame) -> Result<(), PaseoError> {
        // A push proves inbound liveness after a probe, but must never defer
        // periodic pings. The daemon's application lease also needs traffic
        // from clients that only read a busy stream.
        if matches!(self.probe, Probe::Sent(_)) {
            self.probe = Probe::idle();
        }
        match frame {
            Frame::Binary(bytes) => {
                let _result = self.events.send(PaseoEvent::Binary {
                    generation: self.generation,
                    bytes,
                });
            }
            Frame::Text(text) => match wire::envelope(&text)? {
                Envelope::Session { message } => self.receive_session(message)?,
                Envelope::HelloRejected { reason } => return Err(reason.into()),
                Envelope::Pong | Envelope::Unknown => {}
            },
        }
        Ok(())
    }

    fn receive_session(&mut self, message: Value) -> Result<(), PaseoError> {
        if let Some(server) = wire::server_info(&message)? {
            let state = self.state.borrow();
            if let PaseoConnection::Connected {
                server: current, ..
            } = &*state
                && current.server_id != server.server_id
            {
                return Err(PaseoError::IdentityMismatch);
            }
            drop(state);
            self.server_info(server);
        }
        let kind = wire::message_type(&message)?;
        let refusal = kind == "rpc_error";
        let matched = wire::request_id(&message)?.and_then(|request_id| {
            let pending = self.pending.get(request_id)?;
            (refusal || pending.response_type == kind).then_some(request_id)
        });
        let waiter = matched.and_then(|id| self.pending.remove(id));
        let message = Arc::new(message);
        // Publish before unblocking the request waiter. Terminal and streaming
        // observers use the exact reply as a watermark before consuming binary.
        self.publish_session(Arc::clone(&message));
        if let Some(waiter) = waiter {
            let reply = if refusal {
                Err(wire::refusal(&message))
            } else if waiter.deadline <= Instant::now() {
                Err(PaseoError::RequestTimeout)
            } else {
                Ok(Arc::unwrap_or_clone(message))
            };
            let _result = waiter.reply.send(reply);
        }
        Ok(())
    }

    fn session_event(&self, message: Value) {
        self.publish_session(Arc::new(message));
    }

    fn publish_session(&self, message: Arc<Value>) {
        let _result = self.events.send(PaseoEvent::Session {
            generation: self.generation,
            message,
        });
    }

    fn server_info(&self, server: PaseoServer) {
        let _modified = self.state.send_if_modified(|state| {
            if let PaseoConnection::Connected {
                server: previous, ..
            } = state
                && **previous == server
            {
                return false;
            }
            *state = PaseoConnection::Connected {
                generation: self.generation,
                server: Arc::new(server),
            };
            true
        });
    }

    fn expire_waiters(&mut self) {
        let now = Instant::now();
        self.pending
            .retain(|_, waiter| !waiter.reply.is_closed() || waiter.deadline <= now);
        // extract_if drops socket-owned waiters while moving out their senders.
        for (_, waiter) in self.pending.extract_if(|_, waiter| waiter.deadline <= now) {
            let _result = waiter.reply.send(Err(PaseoError::RequestTimeout));
        }
    }

    fn fail_waiters(&mut self) {
        for (_, waiter) in self.pending.drain() {
            let _result = waiter.reply.send(Err(PaseoError::OutcomeUnknown));
        }
    }

    async fn on_timer(&mut self) -> Result<(), PaseoError> {
        self.expire_waiters();
        match self.probe {
            Probe::Idle(deadline) if deadline <= Instant::now() => {
                self.wire.send(wire::ping()).await?;
                self.probe = Probe::Sent(deadline_after(PROBE_TIMEOUT));
            }
            Probe::Sent(deadline) if deadline <= Instant::now() => {
                return Err(PaseoError::Disconnected);
            }
            Probe::Idle(_) | Probe::Sent(_) => {}
        }
        Ok(())
    }
}

#[derive(Clone, Copy)]
enum Probe {
    Idle(Instant),
    Sent(Instant),
}

impl Probe {
    fn idle() -> Self {
        Self::Idle(deadline_after(HEARTBEAT_INTERVAL))
    }

    fn deadline(self) -> Instant {
        match self {
            Self::Idle(deadline) | Self::Sent(deadline) => deadline,
        }
    }
}

fn deadline_after(duration: Duration) -> Instant {
    let now = Instant::now();
    // A deadline that cannot be represented must expire, rather than disable recovery.
    now.checked_add(duration).unwrap_or(now)
}
