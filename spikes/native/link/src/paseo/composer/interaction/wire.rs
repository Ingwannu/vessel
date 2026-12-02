//! Permission responses carry a server-issued key; cancel uses ordinary RPC correlation.

use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::sync::broadcast;

use super::{Behavior, Decision, RequestId, Response};
use crate::paseo::{
    composer::AgentId,
    transport::{PaseoClient, PaseoConnection, PaseoError, PaseoEvent, PaseoGeneration},
};

const PERMISSION_TIMEOUT: Duration = Duration::from_secs(15);

/// An interaction failed before a validated acknowledgement.
#[derive(Debug, thiserror::Error)]
pub enum InteractionError {
    /// An authenticated request was refused or its connection changed.
    #[error(transparent)]
    Transport(#[from] PaseoError),
    /// The daemon reply did not carry the expected typed fields.
    #[error("Invalid interaction reply")]
    Codec(#[from] serde_json::Error),
    /// The response was attributed to another agent.
    #[error("The daemon replied for a different agent.")]
    WrongAgent,
    /// The daemon returned a cancellation failure.
    #[error("{0}")]
    StopRefused(String),
    /// The connection or event feed retired before confirmation.
    #[error("The permission reply could not be confirmed.")]
    PermissionUncertain,
    /// The native executor did not complete the pending action.
    #[error("The action could not be confirmed.")]
    TaskStopped(#[source] tokio::task::JoinError),
    /// The daemon did not acknowledge the permission reply by the deadline.
    #[error("The permission reply could not be confirmed before the deadline.")]
    PermissionTimeout(#[source] tokio::time::error::Elapsed),
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AnswerRequest<'a> {
    #[serde(rename = "type")]
    kind: RequestKind,
    agent_id: &'a AgentId,
    request_id: &'a RequestId,
    response: &'a Decision,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct StopRequest<'a> {
    #[serde(rename = "type")]
    kind: RequestKind,
    agent_id: &'a AgentId,
}

#[derive(Serialize)]
enum RequestKind {
    #[serde(rename = "agent_permission_response")]
    Permission,
    #[serde(rename = "cancel_agent_request")]
    Stop,
}

#[derive(Deserialize)]
struct Reply<T> {
    payload: T,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Resolved {
    agent_id: AgentId,
    request_id: RequestId,
    subscription_id: Option<String>,
    resolution: ResolvedDecision,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ResolvedDecision {
    behavior: Behavior,
    selected_action_id: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Stopped {
    agent_id: AgentId,
    error: Option<String>,
}

/// Answer one exact provider request on its original authenticated generation.
///
/// # Errors
///
/// A connection or protocol failure can leave the action unconfirmed.
/// This operation does not replay after a disconnect.
pub async fn respond(
    client: &PaseoClient,
    generation: PaseoGeneration,
    agent_id: &AgentId,
    request_id: &RequestId,
    response: Response,
) -> Result<(), InteractionError> {
    let command = AnswerRequest {
        kind: RequestKind::Permission,
        agent_id,
        request_id,
        response: &response.0,
    };
    // request_on would mint another ID, which the provider would not recognize.
    // Subscribe first, since the ownerless reply can come immediately.
    let events = client.subscribe();
    let mut connection = client.connection();
    let confirm = async {
        client
            .send_on(generation, serde_json::to_value(command)?)
            .await?;
        resolved(events, generation, agent_id, request_id, &response.0).await
    };
    let retired = connection.wait_for(|state| {
        !matches!(state, PaseoConnection::Connected { generation: current, .. } if *current == generation)
    });
    tokio::select! {
        result = tokio::time::timeout(PERMISSION_TIMEOUT, confirm) =>
            result.map_err(InteractionError::PermissionTimeout)?,
        _ = retired => Err(InteractionError::PermissionUncertain),
    }
}

async fn resolved(
    mut events: broadcast::Receiver<PaseoEvent>,
    generation: PaseoGeneration,
    agent_id: &AgentId,
    request_id: &RequestId,
    decision: &Decision,
) -> Result<(), InteractionError> {
    loop {
        let event = events
            .recv()
            .await
            .map_err(|_retired| InteractionError::PermissionUncertain)?;
        let PaseoEvent::Session {
            generation: source,
            message,
        } = event
        else {
            continue;
        };
        if source != generation {
            continue;
        }
        let result = permission_reply(&message, agent_id, request_id, decision)?;
        if let Some(result) = result {
            return result;
        }
    }
}

fn permission_reply(
    message: &Value,
    agent_id: &AgentId,
    request_id: &RequestId,
    decision: &Decision,
) -> Result<Option<Result<(), InteractionError>>, InteractionError> {
    let kind = message.get("type").and_then(Value::as_str);
    let tagged_id = message
        .pointer("/payload/requestId")
        .or_else(|| message.get("requestId"))
        .and_then(Value::as_str);
    if tagged_id != Some(request_id.0.as_ref()) {
        return Ok(None);
    }
    if kind == Some("rpc_error") {
        return Ok(Some(Err(PaseoError::Refused.into())));
    }
    if kind != Some("agent_permission_resolved") {
        return Ok(None);
    }
    let resolved = Reply::<Resolved>::deserialize(message)?.payload;
    // An owned observation can be triggered by another client. The direct
    // result on this socket has no subscription ID.
    let matches = resolved.subscription_id.is_none()
        && &resolved.agent_id == agent_id
        && &resolved.request_id == request_id
        && resolved.resolution.behavior == decision.behavior()
        && resolved.resolution.selected_action_id.as_deref() == decision.action_id();
    Ok(matches.then_some(Ok(())))
}

/// Ask the original daemon to stop the agent's foreground turn and await its reply.
///
/// # Errors
///
/// The daemon can explicitly refuse the cancellation, or the request can be
/// unconfirmed if the connection changes.
pub async fn stop(
    client: &PaseoClient,
    generation: PaseoGeneration,
    agent_id: &AgentId,
) -> Result<(), InteractionError> {
    let command = StopRequest {
        kind: RequestKind::Stop,
        agent_id,
    };
    let reply = client
        .request_on(
            generation,
            serde_json::to_value(command)?,
            "cancel_agent_response",
        )
        .await?;
    let stopped = serde_json::from_value::<Reply<Stopped>>(reply)?.payload;
    if &stopped.agent_id != agent_id {
        return Err(InteractionError::WrongAgent);
    }
    match stopped.error {
        Some(error) => Err(InteractionError::StopRefused(error)),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests;
