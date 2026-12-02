//! Passive OS launch requests for the Paseo shell. The shell owns windows and
//! selection, and applies the result only while its navigation is still current.

mod agent;
mod input;
#[cfg(any(target_os = "linux", windows))]
mod ipc;
pub(super) mod workspace;

use std::{ffi::OsString, sync::Arc};

use gpui::{App, Application, Entity};
use thiserror::Error;
use tokio::{runtime::Handle, sync::watch};
use vessel_app_link::paseo::{
    agents::Error as AgentError,
    projects::{DirectoryError, HostId, Project, ProjectDirectory},
    transport::{PaseoClient, PaseoConnection, PaseoError, PaseoGeneration, PaseoServer},
};

use super::{Selection, projects};
use agent::AgentPlacement;
pub(super) use input::LaunchRequest;

/// Lets an OS notification callback enqueue only its retained agent target.
#[derive(Clone, Debug)]
pub(super) struct NotificationSender(watch::Sender<Option<LaunchRequest>>);

/// A notification could not enqueue its agent target.
#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
pub(super) enum NotificationOpenError {
    /// One of the captured identities is invalid.
    #[error("The notification has an invalid agent target")]
    InvalidTarget,
    /// The shell has already dropped its launch inbox.
    #[error("The desktop is no longer receiving navigation")]
    InboxClosed,
}

impl NotificationSender {
    /// Queue the exact IDs captured by the notification owner. Enqueueing
    /// leaves host authorization and placement resolution to the shell.
    pub(super) fn open_agent(&self, host: &str, agent: &str) -> Result<(), NotificationOpenError> {
        let target = input::AgentTarget::from_ids(host.to_owned(), agent.to_owned())
            .ok_or(NotificationOpenError::InvalidTarget)?;
        self.0
            .send(Some(LaunchRequest::Agent(target)))
            .map_err(|_closed| NotificationOpenError::InboxClosed)
    }
}

/// A navigation request or a plain request to show the retained window.
#[derive(Clone, Debug)]
pub(super) enum LaunchEvent {
    /// A second invocation with no arguments asks for the existing window.
    #[cfg(any(target_os = "linux", windows))]
    Reopen,
    /// Carry the validated navigation intent through host resolution.
    Navigate(LaunchRequest),
}

/// Holds the newest launch until the window can receive it, including a
/// `LaunchServices` event delivered before the first GPUI root is mounted.
#[derive(Debug)]
pub(super) struct LaunchInbox {
    sender: watch::Sender<Option<LaunchRequest>>,
    receiver: watch::Receiver<Option<LaunchRequest>>,
    #[cfg(any(target_os = "linux", windows))]
    reopen: watch::Receiver<()>,
    #[cfg(any(target_os = "linux", windows))]
    _owner: Option<ipc::Owner>,
}

impl LaunchInbox {
    /// Elect or notify the running instance before creating GPUI. Pass argv
    /// without argv[0]. A secondary returns without opening a window.
    pub(super) fn start(args: impl IntoIterator<Item = OsString>) -> Option<Self> {
        let args: Vec<_> = args.into_iter().collect();
        let request = input::argv(args.iter().cloned());
        let (sender, receiver) = watch::channel(None);
        #[cfg(any(target_os = "linux", windows))]
        let (reopen_sender, reopen) = watch::channel(());
        #[cfg(any(target_os = "linux", windows))]
        let owner = {
            let admitted = (args.is_empty() || request.is_some()).then_some(args.as_slice());
            match ipc::start(admitted, ipc::Publisher::new(sender.clone(), reopen_sender)) {
                ipc::Instance::Primary(owner) => owner,
                ipc::Instance::Secondary => return None,
            }
        };
        // Keep a concurrently forwarded event ahead of cold argv. The
        // publisher's lock makes that ordering independent of boot timing.
        if let Some(request) = request {
            let _queued = sender.send_if_modified(|pending| {
                if pending.is_some() {
                    return false;
                }
                *pending = Some(request);
                true
            });
        }
        Some(Self {
            sender,
            receiver,
            #[cfg(any(target_os = "linux", windows))]
            reopen,
            #[cfg(any(target_os = "linux", windows))]
            _owner: owner,
        })
    }

    /// Install the OS callback before running GPUI.
    pub(super) fn register_urls(&self, application: &Application) {
        let sender = self.sender.clone();
        let _application = application.on_open_urls(move |urls| {
            if let Some(request) = urls.iter().find_map(|url| input::association(url)) {
                // An invalid activation leaves the already queued request intact.
                drop(sender.send_replace(Some(request)));
            }
        });
    }

    /// Capture a sender for the lifetime of the OS notification callbacks.
    pub(super) fn notification_sender(&self) -> NotificationSender {
        NotificationSender(self.sender.clone())
    }

    /// Receive a new request, including one already queued at startup.
    pub(super) async fn next(&mut self) -> Option<LaunchEvent> {
        #[cfg(any(target_os = "linux", windows))]
        if self.reopen.has_changed().is_ok() {
            let reopened = tokio::select! {
                biased;
                navigation = Self::next_navigation(&mut self.receiver) => return navigation,
                reopened = self.reopen.changed() => reopened,
            };
            if reopened.is_ok() {
                return Some(LaunchEvent::Reopen);
            }
        }
        Self::next_navigation(&mut self.receiver).await
    }

    async fn next_navigation(
        receiver: &mut watch::Receiver<Option<LaunchRequest>>,
    ) -> Option<LaunchEvent> {
        receiver.changed().await.ok()?;
        receiver
            .borrow_and_update()
            .clone()
            .map(LaunchEvent::Navigate)
    }

    /// Whether an activation arrived while the previous one was being resolved.
    pub(super) fn has_newer(&self) -> bool {
        self.receiver.has_changed().unwrap_or(false)
    }
}

/// A launch outcome verified against one authenticated connection.
#[derive(Debug)]
pub(super) struct ResolvedLaunch {
    /// Exact server that answered the operation.
    pub(super) host: HostId,
    /// Preserve the connection and its routes when navigating the same host.
    pub(super) client: PaseoClient,
    /// Operation generation, checked at the point where the shell applies it.
    pub(super) generation: PaseoGeneration,
    /// Project or agent selection supplied by that server.
    pub(super) route: LaunchRoute,
}

impl ResolvedLaunch {
    /// A reply from a disconnected or replaced generation may no longer navigate.
    pub(super) fn is_current(&self) -> bool {
        authenticated(&self.client).is_some_and(|(generation, server)| {
            generation == self.generation && server.server_id == self.host.as_str()
        })
    }
}

/// The only two effects an OS launch can request.
#[derive(Debug)]
pub(super) enum LaunchRoute {
    /// Register and select a project, leaving workspace creation to the user.
    Project(Project),
    /// Navigate to an existing agent within its daemon-assigned placement.
    Agent(AgentPlacement),
}

impl LaunchRoute {
    /// Apply an already admitted launch to the selected host's shared state.
    pub(super) fn select(self, selection: &Entity<Selection>, cx: &mut App) {
        match self {
            Self::Project(project) => projects::select_project(selection, &project.id, cx),
            Self::Agent(placement) => {
                let next = Selection {
                    project_id: Some(placement.project.as_str().to_owned()),
                    workspace_id: Some(placement.workspace.as_str().to_owned()),
                    workspace_cwd: Some(placement.directory.as_str().to_owned()),
                    agent_id: Some(placement.agent.as_str().to_owned()),
                };
                selection.update(cx, |state, cx| {
                    if *state != next {
                        *state = next;
                        cx.notify();
                    }
                });
            }
        }
    }
}

/// Launch failures use fixed display strings before anything goes to the shell.
#[derive(Debug, Error)]
pub(super) enum LaunchError {
    /// The authenticated connection was unavailable or changed.
    #[error("Desktop launch could not reach the requested host")]
    Connection(#[from] PaseoError),
    /// The connection changed between admission and use.
    #[error("Desktop launch lost its authenticated host")]
    StaleHost,
    /// The manager has no usable verified registration for this destination.
    #[error("Desktop launch requires an online, verified host registration")]
    UnverifiedHost,
    /// A typed directory operation was refused or failed.
    #[error("Desktop launch could not resolve the project or host directory")]
    Directory(#[from] DirectoryError),
    /// The exact agent lookup failed or returned an invalid reply.
    #[error("Desktop launch could not resolve the requested agent")]
    AgentLookup(#[from] AgentError),
    /// A required identity or checkout field was malformed.
    #[error("Desktop launch received invalid navigation data ({0})")]
    InvalidNavigation(&'static str),
    /// The exact ID has no usable workspace on that host.
    #[error("Desktop launch could not find the requested agent in a workspace")]
    AgentUnavailable,
}

/// Resolve against the local manager, or an exact existing destination of that
/// manager. `origin` must be the shell's locally configured client.
pub(super) async fn resolve(
    request: LaunchRequest,
    origin: &PaseoClient,
    active: Option<&PaseoClient>,
    runtime: &Handle,
) -> Result<ResolvedLaunch, LaunchError> {
    let local_generation = origin.wait_connected().await?;
    let (generation, local_server) = authenticated(origin).ok_or(LaunchError::StaleHost)?;
    if generation != local_generation {
        return Err(LaunchError::StaleHost);
    }
    let local_host =
        HostId::try_from(local_server.server_id.clone()).map_err(LaunchError::InvalidNavigation)?;
    let directory = ProjectDirectory::new(origin.clone(), local_generation);
    match request {
        LaunchRequest::Project(path) => Ok(ResolvedLaunch {
            host: local_host,
            client: origin.clone(),
            generation: local_generation,
            route: LaunchRoute::Project(directory.add_project(&path).await?),
        }),
        LaunchRequest::Agent(target) => {
            let client = if target.host == local_host {
                origin.clone()
            } else {
                let registered = directory.hosts().await?;
                if registered.server_id() != &local_host
                    || !registered
                        .hosts
                        .iter()
                        // Check the first matching row because the daemon's
                        // route lookup selects that same registration.
                        .find(|entry| entry.server_id.as_ref() == Some(&target.host))
                        .is_some_and(|entry| entry.verified_server_id() == Some(&target.host))
                {
                    return Err(LaunchError::UnverifiedHost);
                }
                match active.filter(|client| {
                    authenticated(client)
                        .is_some_and(|(_, server)| server.server_id == target.host.as_str())
                }) {
                    Some(client) => client.clone(),
                    None => origin.routed(target.host.as_str(), runtime)?,
                }
            };
            let generation = client.wait_connected().await?;
            if !authenticated(&client).is_some_and(|(current, server)| {
                current == generation && server.server_id == target.host.as_str()
            }) {
                return Err(LaunchError::StaleHost);
            }
            let placement = agent::fetch(&client, generation, target.agent).await?;
            Ok(ResolvedLaunch {
                host: target.host,
                client,
                generation,
                route: LaunchRoute::Agent(placement),
            })
        }
    }
}

fn authenticated(client: &PaseoClient) -> Option<(PaseoGeneration, Arc<PaseoServer>)> {
    match &*client.connection().borrow() {
        PaseoConnection::Connected { generation, server } => {
            Some((*generation, Arc::clone(server)))
        }
        PaseoConnection::Connecting | PaseoConnection::Disconnected { .. } => None,
    }
}
