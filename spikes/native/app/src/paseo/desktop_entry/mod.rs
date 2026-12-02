//! Passive OS launch requests for the Paseo shell. The shell owns windows and
//! selection, and applies the result only while its navigation is still current.

mod agent;
mod input;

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

/// Holds the newest launch until the window can receive it, including a
/// LaunchServices event delivered before the first GPUI root is mounted.
#[derive(Debug)]
pub(super) struct LaunchInbox(watch::Receiver<Option<LaunchRequest>>);

impl LaunchInbox {
    /// Install the OS callback before running GPUI. Pass argv without argv[0].
    pub(super) fn register(
        application: &Application,
        args: impl IntoIterator<Item = OsString>,
    ) -> Self {
        let (sender, receiver) = watch::channel(None);
        if let Some(request) = input::argv(args) {
            drop(sender.send_replace(Some(request)));
        }
        application.on_open_urls(move |urls| {
            if let Some(request) = urls.iter().find_map(|url| input::association(url)) {
                // An invalid activation leaves the already queued request intact.
                drop(sender.send_replace(Some(request)));
            }
        });
        Self(receiver)
    }

    /// Receive a new request, including one already queued at startup.
    pub(super) async fn next(&mut self) -> Option<LaunchRequest> {
        self.0.changed().await.ok()?;
        self.0.borrow_and_update().clone()
    }

    /// Whether an activation arrived while the previous one was being resolved.
    pub(super) fn has_newer(&self) -> bool {
        self.0.has_changed().unwrap_or(false)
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
    /// The manager does not know this destination.
    #[error("Desktop launch refers to an unregistered host")]
    UnknownHost,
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
                        .any(|entry| entry.server_id.as_ref() == Some(&target.host))
                {
                    return Err(LaunchError::UnknownHost);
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
