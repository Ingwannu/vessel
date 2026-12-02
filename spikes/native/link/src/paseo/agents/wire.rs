use serde::{Deserialize, Serialize};
use serde_json::{Value, from_value, json};

use crate::paseo::{
    composer::interaction::Snapshot,
    transport::{PaseoClient, PaseoError, PaseoGeneration},
};

/// A failure reading the original daemon's agent state.
#[derive(Debug, thiserror::Error)]
pub enum AgentError {
    /// Connection, transport, or RPC rejection.
    #[error(transparent)]
    Transport(#[from] PaseoError),
    /// The host returned malformed JSON fields.
    #[error("Unexpected agent response: {0}")]
    Decode(#[from] serde_json::Error),
    /// The owning daemon refused the request.
    #[error("{0}")]
    Daemon(String),
    /// The reply violated the expected identity or pagination contract.
    #[error("Unexpected agent response: {0}")]
    Protocol(&'static str),
    /// Live delivery requires a fresh owned snapshot.
    #[error("The agent event feed fell behind")]
    Lagged,
}

/// Read-only metadata from the owning daemon's directory.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Agent {
    /// Opaque ID scoped to the original server.
    pub id: String,
    /// Exact workspace identity when recorded by the daemon.
    pub workspace_id: Option<String>,
    /// Working directory on the original host.
    pub cwd: String,
    /// Display name when assigned.
    pub title: Option<String>,
    /// Provider display fallback, including plugin providers.
    pub provider: String,
    /// Current daemon lifecycle.
    pub status: Status,
    /// Ordering time assigned by the daemon.
    pub updated_at: String,
    /// Archived entries are omitted from the active workspace list.
    pub archived_at: Option<String>,
    /// An unavailable provider cannot accept a prompt.
    #[serde(default)]
    pub provider_unavailable: bool,
    /// Outstanding requests and the turn from this same authorized snapshot.
    #[serde(flatten)]
    pub interactions: Snapshot,
}

/// The daemon's lifecycle state.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    /// Provider is starting.
    Initializing,
    /// Agent has no active turn.
    Idle,
    /// Agent has an active turn.
    Running,
    /// The last operation failed.
    Error,
    /// The agent is closed.
    Closed,
    /// A newer daemon state has no known sending semantics.
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct DirectoryPage {
    pub subscription_id: Option<String>,
    pub entries: Vec<DirectoryEntry>,
    pub page_info: PageInfo,
}

#[derive(Debug, Deserialize)]
pub(super) struct DirectoryEntry {
    pub agent: Agent,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct PageInfo {
    pub next_cursor: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub(super) enum DirectoryUpdate {
    Upsert {
        agent: Agent,
    },
    Remove {
        #[serde(rename = "agentId")]
        agent_id: String,
    },
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub(super) struct Cursor {
    pub epoch: String,
    pub seq: u64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct TimelinePage {
    pub agent_id: String,
    pub epoch: String,
    pub reset: bool,
    pub start_cursor: Option<Cursor>,
    pub end_cursor: Option<Cursor>,
    pub has_older: bool,
    pub has_newer: bool,
    pub entries: Vec<Entry>,
    pub window: TimelineWindow,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct TimelineWindow {
    pub max_seq: u64,
}

/// A row projected by the daemon, ordered by the first source sequence.
#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    /// Stable ordering key across incremental projection updates.
    pub seq_start: u64,
    /// Highest covered source sequence, which can grow when a row is merged.
    pub seq_end: u64,
    /// Original timestamp supplied by the daemon.
    pub timestamp: String,
    /// The display payload.
    pub item: Item,
}

/// Timeline items rendered by the GPUI conversation pane.
#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Item {
    /// The user's original message.
    UserMessage {
        /// Prompt text as recorded on the original daemon.
        text: String,
    },
    /// Markdown returned by the provider.
    AssistantMessage {
        /// Reply text, potentially merged across multiple source events.
        text: String,
    },
    /// Provider reasoning.
    Reasoning {
        /// Provider-supplied reasoning or summary.
        text: String,
    },
    /// Daemon-projected tool lifecycle.
    ToolCall {
        /// Provider tool name.
        name: String,
        /// Latest execution state in the projected window.
        status: String,
        /// Tool presentation fields supplied by the daemon.
        detail: ToolDetail,
    },
    /// Provider checklist.
    Todo {
        /// Tasks in daemon order.
        items: Vec<Todo>,
    },
    /// An error persisted in the timeline.
    Error {
        /// Error text visible in the original conversation.
        message: String,
    },
    /// A daemon-projected notification.
    Notification {
        /// Daemon severity label.
        level: String,
        /// Notification text stored in the conversation.
        message: String,
    },
    /// Context compaction progress.
    Compaction {
        /// Host-reported progress or completion.
        status: String,
    },
    /// A plugin-supplied timeline event.
    Plugin {
        /// Producer ID scoped to this daemon.
        #[serde(rename = "pluginId")]
        plugin_id: String,
        /// The plugin's own row type.
        kind: String,
    },
    /// A newer timeline item whose layout is unavailable on this client.
    #[serde(other)]
    Unknown,
}

/// Presentation fields shared by the provider-specific tool details.
#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ToolDetail {
    /// Tool command line, when present.
    pub command: Option<String>,
    /// Tool target path, when present.
    pub file_path: Option<String>,
    /// Search terms, when present.
    pub query: Option<String>,
    /// Fetch target, when present.
    pub url: Option<String>,
    /// Tool summary label, when present.
    pub label: Option<String>,
    /// Tool summary description, when present.
    pub description: Option<String>,
}

/// An item in a provider checklist.
#[derive(Debug, Deserialize, PartialEq, Eq)]
pub struct Todo {
    /// The task's description.
    pub text: String,
    /// Whether the task is complete.
    pub completed: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct TimelineSubscription {
    pub subscription_id: String,
    pub agent_ids: Vec<String>,
}

/// Exact-ID lookup for a deep link to an agent on the supplied host.
#[derive(Debug, Deserialize)]
pub struct AgentPlacement {
    /// The agent may have been deleted between link creation and opening.
    pub agent: Option<Agent>,
    /// Paseo's project placement describes the directory's project key.
    pub project: Option<ProjectPlacement>,
}

/// Project placement from `fetch_agent_response`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectPlacement {
    /// Project lookup key as defined by `ProjectPlacementPayloadSchema`.
    pub project_key: String,
    /// Exact checkout selected on the original host.
    pub checkout: ProjectCheckout,
}

/// Workspace checkout location from the daemon's project placement.
#[derive(Debug, Deserialize)]
pub struct ProjectCheckout {
    /// The workspace directory can differ from the agent's working directory.
    pub cwd: String,
}

/// Resolve an opaque agent ID using its already authenticated original host.
///
/// # Errors
/// Returns an error for a disconnected host, a daemon refusal, or an invalid response.
pub async fn fetch_agent(
    client: &PaseoClient,
    generation: PaseoGeneration,
    agent_id: &str,
) -> Result<AgentPlacement, AgentError> {
    let message = client
        .request_on(
            generation,
            json!({ "type": "fetch_agent_request", "agentId": agent_id }),
            "fetch_agent_response",
        )
        .await?;
    let reply: AgentPlacement = payload(message)?;
    if reply
        .agent
        .as_ref()
        .is_some_and(|agent| agent.id != agent_id)
    {
        return Err(AgentError::Protocol("the host returned a different agent"));
    }
    Ok(reply)
}

pub(super) fn payload<T: serde::de::DeserializeOwned>(mut message: Value) -> Result<T, AgentError> {
    let payload = message
        .get_mut("payload")
        .ok_or(AgentError::Protocol("missing payload"))?
        .take();
    if let Some(error) = payload.get("error").and_then(Value::as_str) {
        return Err(AgentError::Daemon(error.to_owned()));
    }
    Ok(from_value(payload)?)
}
