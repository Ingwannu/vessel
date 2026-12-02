//! Project the shared authenticated agent lookup onto desktop selection.

use vessel_app_link::paseo::{
    agents::fetch_agent,
    projects::{DirectoryPath, ProjectId, WorkspaceId},
    transport::{PaseoClient, PaseoGeneration},
};

use super::LaunchError;

/// Exact daemon agent identity, independent of its short ID or display title.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct AgentId(String);

impl AgentId {
    /// Preserve the validated wire ID for lookup and selection.
    pub(super) fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for AgentId {
    type Error = &'static str;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        if value.trim().is_empty() || value.chars().any(char::is_control) {
            return Err("invalid agent identity");
        }
        Ok(Self(value))
    }
}

/// The values the shell needs to select this agent's existing workspace.
#[derive(Debug)]
pub(in crate::paseo) struct AgentPlacement {
    /// The exact agent, verified against the requested ID.
    pub(super) agent: AgentId,
    /// The daemon's project placement, independent of the checkout path.
    pub(super) project: ProjectId,
    /// The daemon's exact workspace ID, even when another shares its cwd.
    pub(super) workspace: WorkspaceId,
    /// The daemon's workspace directory, which may differ from the agent cwd.
    pub(super) directory: DirectoryPath,
}

pub(super) async fn fetch(
    client: &PaseoClient,
    generation: PaseoGeneration,
    requested: AgentId,
) -> Result<AgentPlacement, LaunchError> {
    let reply = fetch_agent(client, generation, requested.as_str()).await?;
    let (Some(agent), Some(project)) = (reply.agent, reply.project) else {
        return Err(LaunchError::AgentUnavailable);
    };
    let workspace = agent.workspace_id.ok_or(LaunchError::AgentUnavailable)?;
    Ok(AgentPlacement {
        // The link lookup has already checked that the returned ID is exact.
        agent: requested,
        project: ProjectId::try_from(project.project_key)
            .map_err(LaunchError::InvalidNavigation)?,
        workspace: WorkspaceId::try_from(workspace).map_err(LaunchError::InvalidNavigation)?,
        directory: DirectoryPath::try_from(project.checkout.cwd)
            .map_err(LaunchError::InvalidNavigation)?,
    })
}
