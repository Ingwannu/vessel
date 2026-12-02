//! Typed Paseo permission and interruption boundary for the displayed agent.

mod question;
mod wire;

use std::{fmt, sync::Arc};

use serde::{Deserialize, Serialize};
use vessel_proto::RawJson;

pub use question::{Answer, Form, OptionLabel, Question};
pub use wire::{InteractionError, respond, stop};

/// Identifies one provider request within the original agent.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq, Hash)]
#[serde(transparent)]
pub struct RequestId(Arc<str>);

/// Identifies the active turn shown by the daemon.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Turn {
    turn_id: Arc<str>,
}

/// The interaction fields of the original daemon's complete agent snapshot.
#[derive(Clone, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    /// Current turn, when the daemon has published one.
    pub active_turn: Option<Turn>,
    /// The daemon's outstanding permission requests, in source order.
    #[serde(default)]
    pub pending_permissions: Vec<Permission>,
}

impl fmt::Debug for Snapshot {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Snapshot")
            .field("active_turn", &self.active_turn)
            .field("pending_count", &self.pending_permissions.len())
            .finish()
    }
}

/// Display data for one request. Opaque inputs are never logged.
#[derive(Clone, Deserialize, PartialEq, Eq)]
pub struct Permission {
    /// The provider's original request ID.
    pub id: RequestId,
    /// Used to select the ordinary approval card or the question form.
    pub kind: Kind,
    /// Provider's tool name or a title fallback.
    pub name: Arc<str>,
    /// Provider's readable title, when present.
    pub title: Option<Arc<str>>,
    /// Provider's explanation of the proposed operation.
    pub description: Option<Arc<str>>,
    /// Original action order, labels, and scope IDs.
    #[serde(default)]
    pub actions: Vec<Action>,
    input: Option<Arc<RawJson>>,
    detail: Option<Arc<RawJson>>,
    metadata: Option<Arc<RawJson>>,
}

impl fmt::Debug for Permission {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Provider descriptions and action scopes can contain private input.
        formatter
            .debug_struct("Permission")
            .field("kind", &self.kind)
            .field("action_count", &self.actions.len())
            .finish_non_exhaustive()
    }
}

impl Permission {
    /// Return provider-supplied plan text through its typed fields.
    #[must_use]
    pub fn plan(&self) -> Option<String> {
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Plan {
            plan_text: Option<String>,
            plan: Option<String>,
        }
        self.metadata
            .as_deref()
            .and_then(|value| {
                serde_json::from_str::<Plan>(value.as_text())
                    .ok()?
                    .plan_text
            })
            .or_else(|| {
                serde_json::from_str::<Plan>(self.input.as_deref()?.as_text())
                    .ok()?
                    .plan
            })
    }

    /// Raw provider details are visible as text so a user can review the exact scope.
    #[must_use]
    pub fn details(&self) -> Option<&str> {
        self.detail
            .as_deref()
            .or(self.input.as_deref())
            .map(RawJson::as_text)
    }
}

/// The source request kind determines which actions can be offered.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// Permission for a tool invocation.
    Tool,
    /// Approval of a proposed plan.
    Plan,
    /// A provider supplied user-input form.
    Question,
    /// A provider mode change.
    Mode,
    /// An ordinary request with no specialized presentation.
    Other,
    /// A future schema requires an explicit known action.
    #[serde(other)]
    Unknown,
}

/// A provider-advertised action. IDs carry the provider's exact scope.
#[derive(Clone, Deserialize, PartialEq, Eq)]
pub struct Action {
    id: Arc<str>,
    /// Provider's visible button label.
    pub label: Arc<str>,
    behavior: Behavior,
    variant: Option<Variant>,
}

#[derive(Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Variant {
    Primary,
    Secondary,
    Danger,
    #[serde(other)]
    Unknown,
}

impl fmt::Debug for Action {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Action")
            .field("behavior", &self.behavior)
            .field("primary", &self.primary())
            .finish_non_exhaustive()
    }
}

impl Action {
    /// Use the presentation priority supplied by the provider.
    #[must_use]
    pub fn primary(&self) -> bool {
        self.variant == Some(Variant::Primary)
    }

    /// Preserve the provider's selected scope and allow/deny behavior.
    #[must_use]
    pub fn response(&self) -> Option<Response> {
        match self.behavior {
            Behavior::Allow => Some(Response(Decision::Allow {
                selected_action_id: Some(Arc::clone(&self.id)),
                updated_input: None,
            })),
            Behavior::Deny => Some(Response::deny(Some(Arc::clone(&self.id)))),
            Behavior::Unknown => None,
        }
    }
}

/// A deliberate reply to one displayed request.
pub struct Response(Decision);

impl fmt::Debug for Response {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Response")
            .field("behavior", &self.0.behavior())
            .finish_non_exhaustive()
    }
}

impl Response {
    /// Match the reference's ordinary fallback when the provider supplies no actions.
    #[must_use]
    pub fn allow_once() -> Self {
        Self(Decision::Allow {
            selected_action_id: Some(Arc::from("accept")),
            updated_input: None,
        })
    }

    /// Deny an ordinary permission that has no provider-specific actions.
    #[must_use]
    pub fn decline() -> Self {
        Self::deny(Some(Arc::from("reject")))
    }

    /// Dismiss a user-input request or unsupported newer request.
    #[must_use]
    pub fn dismiss() -> Self {
        Self::deny(None)
    }

    fn deny(selected_action_id: Option<Arc<str>>) -> Self {
        Self(Decision::Deny {
            selected_action_id,
            message: "Denied by user",
        })
    }
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Behavior {
    Allow,
    Deny,
    #[serde(other)]
    Unknown,
}

#[derive(Serialize)]
#[serde(
    tag = "behavior",
    rename_all = "snake_case",
    rename_all_fields = "camelCase"
)]
enum Decision {
    Allow {
        #[serde(skip_serializing_if = "Option::is_none")]
        selected_action_id: Option<Arc<str>>,
        #[serde(skip_serializing_if = "Option::is_none")]
        updated_input: Option<question::UpdatedInput>,
    },
    Deny {
        #[serde(skip_serializing_if = "Option::is_none")]
        selected_action_id: Option<Arc<str>>,
        message: &'static str,
    },
}

impl Decision {
    fn action_id(&self) -> Option<&str> {
        match self {
            Self::Allow {
                selected_action_id, ..
            }
            | Self::Deny {
                selected_action_id, ..
            } => selected_action_id.as_deref(),
        }
    }

    fn behavior(&self) -> Behavior {
        match self {
            Self::Allow { .. } => Behavior::Allow,
            Self::Deny { .. } => Behavior::Deny,
        }
    }
}
