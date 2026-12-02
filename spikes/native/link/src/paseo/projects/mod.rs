//! Typed Paseo directory RPCs. JSON is confined to the transport boundary;
//! host routing, selection and presentation belong to the desktop shell.

pub mod creation;
mod descriptor;
mod wire;

pub mod lifecycle;
pub mod tabs_store;

#[cfg(test)]
mod tests;

pub use descriptor::{
    DirectoryPath, HostDirectory, HostId, HostStatus, HostSummary, Project, ProjectId, Workspace,
    WorkspaceId,
};

use serde::{Deserialize, Serialize, de::DeserializeOwned};
use thiserror::Error;

use super::transport::{PaseoClient, PaseoError, PaseoGeneration};
use wire::{
    DirectorySuggestions, Hosts, OpenProject, Page, ProjectAdded, Projects, WireWorkspace,
    Workspaces,
};

/// An opaque workspace continuation issued by the selected daemon.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Hash, Serialize)]
#[serde(try_from = "String")]
pub struct WorkspaceCursor(String);

impl TryFrom<String> for WorkspaceCursor {
    type Error = &'static str;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        if value.is_empty() {
            return Err("empty workspace cursor");
        }
        Ok(Self(value))
    }
}

/// One page in the selected project's active workspace directory.
#[derive(Debug)]
pub struct WorkspacePage {
    /// Entries in server order, independent of whether agents exist in them.
    pub entries: Vec<Workspace>,
    /// Continue on the same target, filter and order if available.
    pub next: Option<WorkspaceCursor>,
}

/// Failures at the directory protocol boundary.
#[derive(Debug, Error)]
pub enum DirectoryError {
    /// The authenticated session could not complete the request.
    #[error(transparent)]
    Transport(#[from] PaseoError),
    /// The message did not match the directory protocol.
    #[error("Invalid directory response")]
    Decode(#[from] serde_json::Error),
    /// The daemon returned an operation-level error.
    #[error("{0}")]
    Refused(String),
    /// The expected directory data was missing or internally inconsistent.
    #[error("The host returned an incomplete directory response")]
    Incomplete,
}

/// Directory calls scoped to one authenticated connection generation.
#[derive(Clone)]
pub struct ProjectDirectory {
    client: PaseoClient,
    generation: PaseoGeneration,
}

impl std::fmt::Debug for ProjectDirectory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ProjectDirectory").finish_non_exhaustive()
    }
}

impl ProjectDirectory {
    /// Pin a directory action or page sequence to the selected host connection.
    #[must_use]
    pub fn new(client: PaseoClient, generation: PaseoGeneration) -> Self {
        Self { client, generation }
    }

    /// Discover the managing daemon and its registered destinations.
    ///
    /// # Errors
    /// The session or the host directory response was unavailable.
    pub async fn hosts(&self) -> Result<HostDirectory, DirectoryError> {
        let reply: Hosts = self.call(wire::Request::Hosts).await?;
        Ok(reply.directory)
    }

    /// List registered projects, including parents with no active workspace.
    ///
    /// # Errors
    /// The session or the project registry response was unavailable.
    pub async fn projects(&self) -> Result<Vec<Project>, DirectoryError> {
        let reply: Projects = self.call(wire::Request::Projects).await?;
        Ok(reply.projects)
    }

    /// Fetch one page, carrying the daemon's opaque cursor unchanged.
    ///
    /// # Errors
    /// The request failed or returned an invalid continuation or project placement.
    pub async fn workspaces(
        &self,
        project: &ProjectId,
        cursor: Option<&WorkspaceCursor>,
    ) -> Result<WorkspacePage, DirectoryError> {
        let reply: Workspaces = self
            .call(wire::Request::Workspaces { project, cursor })
            .await?;
        let next = match reply.page_info {
            Page {
                has_more: false, ..
            } => None,
            Page {
                has_more: true,
                next_cursor: Some(next),
            } if Some(&next) != cursor => Some(next),
            Page { has_more: true, .. } => return Err(DirectoryError::Incomplete),
        };
        let entries = reply
            .entries
            .into_iter()
            .map(WireWorkspace::resolve)
            .collect::<Vec<_>>();
        if entries.iter().any(|entry| &entry.project.id != project) {
            return Err(DirectoryError::Incomplete);
        }
        Ok(WorkspacePage { entries, next })
    }

    /// Search the selected daemon's folders, including when it is remote.
    ///
    /// # Errors
    /// The daemon could not search the requested folders.
    pub async fn folders(&self, query: &str) -> Result<Vec<DirectoryPath>, DirectoryError> {
        let reply: DirectorySuggestions = self.call(wire::Request::Folders { query }).await?;
        match reply.error {
            Some(error) => Err(DirectoryError::Refused(error)),
            None => Ok(reply.directories),
        }
    }

    /// Register a project by host path without provisioning a workspace.
    ///
    /// # Errors
    /// The daemon could not register the path or return its project descriptor.
    pub async fn add_project(&self, cwd: &DirectoryPath) -> Result<Project, DirectoryError> {
        let reply: ProjectAdded = self.call(wire::Request::AddProject { cwd }).await?;
        required(reply.project, reply.error)
    }

    /// Find or provision the workspace for a folder, preserving the daemon ID.
    ///
    /// # Errors
    /// The daemon could not open the folder or return its workspace descriptor.
    pub async fn open_directory(&self, cwd: &DirectoryPath) -> Result<Workspace, DirectoryError> {
        let reply: OpenProject = self.call(wire::Request::OpenDirectory { cwd }).await?;
        Ok(required(reply.workspace, reply.error)?.resolve())
    }

    async fn call<T: DeserializeOwned>(
        &self,
        request: wire::Request<'_>,
    ) -> Result<T, DirectoryError> {
        let (message, response_type) = request.encode();
        let reply = self
            .client
            .request_on(self.generation, message, response_type)
            .await?;
        Ok(serde_json::from_value::<wire::Response<T>>(reply)?.payload)
    }
}

fn required<T>(value: Option<T>, error: Option<String>) -> Result<T, DirectoryError> {
    match error {
        Some(error) => Err(DirectoryError::Refused(error)),
        None => value.ok_or(DirectoryError::Incomplete),
    }
}
