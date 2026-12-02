//! Presence eligible for the daemon's desktop notification election.
use serde_json::json;

use super::{
    super::transport::{PaseoClient, PaseoError, PaseoGeneration},
    NoticeAgent,
};

/// Actual window visibility, rather than transport connectivity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Visibility {
    /// GPUI's window is active.
    Active,
    /// GPUI's window is in the background.
    Background,
}

/// Bounded wire projection of local UI activity and focused conversation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Presence {
    /// Current window visibility.
    pub visibility: Visibility,
    /// Exact viewed agent on this host, if the route actually displays one.
    pub focused_agent: Option<NoticeAgent>,
    /// Last observed navigation or real UI activity. Heartbeats do not move it.
    pub last_activity: chrono::DateTime<chrono::Utc>,
}

/// Send presence to the generation that owns delivery eligibility.
///
/// # Errors
///
/// Returns transport refusal or a connection generation change.
pub async fn presence(
    client: &PaseoClient,
    generation: PaseoGeneration,
    snapshot: &Presence,
) -> Result<(), PaseoError> {
    let showing = snapshot.visibility == Visibility::Active;
    client.send_on(generation, json!({
        "type": "client_heartbeat",
        "deviceType": "web",
        "focusedAgentId": if showing { snapshot.focused_agent.as_ref().map(NoticeAgent::as_str) } else { None },
        "focusedTerminalId": null,
        "lastActivityAt": snapshot.last_activity.to_rfc3339(),
        "appVisible": showing
    })).await
}
