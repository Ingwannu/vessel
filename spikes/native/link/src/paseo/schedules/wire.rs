//! Schedule record and patch shapes at the Paseo session protocol edge.
use serde::{Deserialize, Serialize};

/// The daemon's opaque schedule key. Short IDs and UUIDs are both possible.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(transparent)]
pub struct ScheduleId(String);

impl ScheduleId {
    /// The daemon key as returned in a schedule response.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A schedule's record without its run history.
#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    /// Stable schedule key on the originating daemon.
    pub id: ScheduleId,
    /// Optional human-assigned display name.
    pub name: Option<String>,
    /// Prompt delivered on each run.
    pub prompt: String,
    /// Rule applied by the daemon.
    pub cadence: Cadence,
    /// Existing agent or instructions for a fresh agent.
    pub target: Target,
    /// Runtime state reported by the daemon.
    pub status: Status,
    /// Original creation instant.
    pub created_at: String,
    /// Next eligible instant if the daemon has one.
    pub next_run_at: Option<String>,
    /// Start of the most recent recorded run.
    pub last_run_at: Option<String>,
    /// Optional expiry instant.
    pub expires_at: Option<String>,
    /// Optional run cap.
    pub max_runs: Option<u64>,
}

/// The record returned by inspect and update, with the daemon's retained runs.
#[derive(Deserialize)]
pub(super) struct Detail {
    #[serde(flatten)]
    pub(super) summary: Summary,
    pub(super) runs: Vec<Run>,
}

/// Wall-clock cron or elapsed milliseconds, without conversion between them.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum Cadence {
    /// Daemon duration, preserved verbatim on read and edit.
    Every {
        /// Positive interval in milliseconds.
        #[serde(rename = "everyMs")]
        every_ms: u64,
    },
    /// Five-field wall-clock rule.
    Cron {
        /// Expression interpreted by the daemon.
        expression: String,
        /// Omission asks the daemon for its default zone.
        #[serde(skip_serializing_if = "Option::is_none")]
        timezone: Option<String>,
    },
}

/// Scheduling target sent to and received from the daemon.
#[derive(Clone, Deserialize, Serialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum Target {
    /// Deliver to an existing Paseo agent, including heartbeats.
    Agent {
        /// Exact existing-agent ID on this holder.
        #[serde(rename = "agentId")]
        agent_id: String,
    },
    /// Launch a fresh agent on every run.
    NewAgent {
        /// Settings accepted by schedule/create.
        config: AgentConfig,
    },
}

/// Launch settings understood by the schedule form. The daemon may store
/// additional settings that this form leaves untouched on update.
#[derive(Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentConfig {
    /// Paseo provider identifier.
    pub provider: String,
    /// Target directory interpreted by the daemon.
    pub cwd: String,
    /// Explicit provider model.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// Explicit provider mode, if present.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode_id: Option<String>,
    /// Explicit thinking option, if present.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thinking_option_id: Option<String>,
    /// Whether completed runs should be archived.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub archive_on_finish: Option<bool>,
    /// Workspace isolation chosen for each fresh agent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub isolation: Option<Isolation>,
}

/// How a new scheduled agent uses its target directory.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Isolation {
    /// Use the selected directory directly.
    #[default]
    Local,
    /// Create a worktree for each run.
    Worktree,
}

/// Daemon lifecycle state, independent of the client clock.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "kebab-case")]
pub enum Status {
    /// The schedule can run at the next due instant.
    Active,
    /// Runs are suspended until resumed.
    Paused,
    /// The daemon has ended the schedule.
    Completed,
}

/// One retained run returned by the daemon's inspect/logs methods.
#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Run {
    /// Stable run identity.
    pub id: String,
    /// Original due time.
    pub scheduled_for: String,
    /// Execution start.
    pub started_at: String,
    /// Execution finish, if available.
    pub ended_at: Option<String>,
    /// Outcome or in-progress state.
    pub status: RunStatus,
    /// Agent recorded for this run.
    pub agent_id: Option<String>,
    /// Workspace recorded for this run, when supplied by the daemon.
    pub workspace_id: Option<String>,
    /// Captured run output.
    pub output: Option<String>,
    /// Daemon-recorded run failure.
    pub error: Option<String>,
}

/// Daemon-reported execution state for an individual run.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum RunStatus {
    /// Execution is in progress.
    Running,
    /// Execution ended normally.
    Succeeded,
    /// Execution ended with a failure.
    Failed,
}

/// Create fields, serialized without absent optional values.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Create {
    /// Optional display name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Prompt to deliver.
    pub prompt: String,
    /// Cadence to persist.
    pub cadence: Cadence,
    /// Agent destination.
    pub target: Target,
    /// Optional run cap.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_runs: Option<u64>,
    /// Optional expiry as RFC 3339.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<String>,
    /// Whether to dispatch a first run immediately.
    pub run_on_create: bool,
}

/// Sparse update. Missing fields keep their stored value; nullable fields
/// carry an explicit clear separately from omission.
#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Update {
    /// Display name change.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<Option<String>>,
    /// Prompt change.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prompt: Option<String>,
    /// Cadence change.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cadence: Option<Cadence>,
    /// Selective fresh-agent settings change.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new_agent_config: Option<AgentPatch>,
    /// Run cap change.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_runs: Option<Option<u64>>,
    /// Expiry change.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<Option<String>>,
}

/// The writable subset of fresh-agent settings.
#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentPatch {
    /// Provider change.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider: Option<String>,
    /// Directory change.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cwd: Option<String>,
    /// Model change, or explicit reset to the provider default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Option<String>>,
    /// Mode change, or explicit reset to the provider default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode_id: Option<Option<String>>,
    /// Thinking change, or explicit reset to the provider default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thinking_option_id: Option<Option<String>>,
    /// Archive preference change.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub archive_on_finish: Option<bool>,
    /// Workspace isolation change.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub isolation: Option<Isolation>,
}

// The supported fields include prompts, paths and run output. Keep typed
// records usable in diagnostics without putting their contents in a log.
macro_rules! record_debug {
    ($($record:ident),+ $(,)?) => {
        $(impl std::fmt::Debug for $record {
            fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.debug_struct(stringify!($record)).finish_non_exhaustive()
            }
        })+
    };
}

record_debug!(
    Summary,
    Target,
    AgentConfig,
    Run,
    Create,
    Update,
    AgentPatch
);
