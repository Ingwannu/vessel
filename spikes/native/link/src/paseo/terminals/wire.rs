//! The terminal subset of the Paseo session schemas.

use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::Value;

use super::TerminalError;

/// Opaque daemon terminal identity, scoped to its selected host.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(transparent)]
pub struct TerminalId(String);

/// Workspace identity and cwd as returned by the selected daemon.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Workspace {
    id: String,
    cwd: String,
}

impl Workspace {
    /// Accept a selected workspace only once both of its routing fields are known.
    #[must_use]
    pub fn new(id: String, cwd: String) -> Option<Self> {
        (!id.is_empty() && !cwd.is_empty()).then_some(Self { id, cwd })
    }

    pub(super) fn id(&self) -> &str {
        &self.id
    }

    pub(super) fn cwd(&self) -> &str {
        &self.cwd
    }
}

/// Metadata used in the workspace's terminal selector.
#[derive(Debug, Clone, Deserialize)]
pub struct Terminal {
    id: TerminalId,
    name: String,
    title: Option<String>,
    #[serde(rename = "isScript", default)]
    script: bool,
}

impl Terminal {
    /// Daemon identity to send on attach or close.
    #[must_use]
    pub const fn id(&self) -> &TerminalId {
        &self.id
    }

    /// The user's title or the daemon's default name.
    #[must_use]
    pub fn label(&self) -> &str {
        self.title.as_deref().unwrap_or(&self.name)
    }

    /// Script terminals stay in the workspace script UI.
    #[must_use]
    pub const fn is_script(&self) -> bool {
        self.script
    }
}

#[derive(Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(transparent)]
pub(super) struct SubscriptionId(String);

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Collection {
    pub(super) subscription_id: Option<SubscriptionId>,
    pub(super) request_id: Option<String>,
    pub(super) workspace_id: Option<String>,
    pub(super) cwd: Option<String>,
    pub(super) terminals: Vec<Terminal>,
}

#[derive(Deserialize)]
pub(super) struct Created {
    pub(super) terminal: Option<Terminal>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Attached {
    pub(super) terminal_id: TerminalId,
    pub(super) request_id: String,
    pub(super) subscription_id: Option<SubscriptionId>,
    pub(super) slot: Option<u8>,
    pub(super) error: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Closed {
    pub(super) terminal_id: TerminalId,
    pub(super) success: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Exited {
    pub(super) terminal_id: TerminalId,
    pub(super) subscription_id: Option<SubscriptionId>,
    pub(super) error: Option<String>,
}

#[derive(Deserialize)]
struct Envelope<T> {
    payload: T,
}

pub(super) fn payload<T: DeserializeOwned>(message: Value) -> Result<T, TerminalError> {
    Ok(serde_json::from_value::<Envelope<T>>(message)?.payload)
}

pub(super) fn borrow_payload<T: DeserializeOwned>(message: &Value) -> Result<T, TerminalError> {
    Ok(Envelope::<T>::deserialize(message)?.payload)
}
