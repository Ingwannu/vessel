//! The TS `agent.create.*` and `creation.subscribe.*` session projections.

use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Value, json};

use super::{AgentCreation, CreatedAgent, CreationError, CreationStatus};
use crate::paseo::{
    projects::WorkspaceId,
    transport::{PaseoClient, PaseoGeneration},
};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Config<'a> {
    cwd: &'a str,
    #[serde(flatten)]
    options: &'a super::catalog::LaunchOptions,
    #[serde(skip_serializing_if = "Option::is_none")]
    title: Option<&'a str>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Create<'a> {
    #[serde(rename = "type")]
    kind: &'static str,
    workspace_id: &'a str,
    idempotency_key: &'a str,
    config: Config<'a>,
    #[serde(skip_serializing_if = "Option::is_none")]
    initial_prompt: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    client_message_id: Option<&'a str>,
}

fn encode(intent: &AgentCreation) -> Result<Value, serde_json::Error> {
    let key = intent.key.to_string();
    let initial_prompt = intent.prompt.as_deref();
    serde_json::to_value(Create {
        kind: "agent.create.request",
        workspace_id: intent.workspace.workspace.as_str(),
        idempotency_key: &key,
        config: Config {
            cwd: intent.workspace.directory.as_str(),
            options: &intent.options,
            title: intent.title.as_deref(),
        },
        initial_prompt,
        // The initial message and its receipt stay the same on explicit recovery.
        client_message_id: initial_prompt.map(|_| key.as_str()),
    })
}

pub(super) async fn submit(
    intent: &AgentCreation,
    client: &PaseoClient,
    generation: PaseoGeneration,
) -> Result<CreationStatus, CreationError> {
    let reply: CreationResponse =
        request(client, generation, encode(intent)?, "agent.create.response").await?;
    let receipt = reply.creation.ok_or_else(|| {
        CreationError::StatusUnavailable(
            reply
                .error
                .unwrap_or_else(|| "The host omitted the creation receipt.".to_owned()),
        )
    })?;
    receipt.status(intent)
}

pub(super) async fn check(
    intent: &AgentCreation,
    client: &PaseoClient,
    generation: PaseoGeneration,
) -> Result<CreationStatus, CreationError> {
    let reply: ReceiptResponse = request(
        client,
        generation,
        json!({
            "type": "creation.subscribe.request",
            "kind": "agent",
            "idempotencyKey": intent.key.to_string(),
            "subscribe": false,
        }),
        "creation.subscribe.response",
    )
    .await?;
    if let Some(error) = reply.error {
        return Err(CreationError::StatusUnavailable(error));
    }
    reply
        .snapshot
        .map_or(Ok(CreationStatus::Absent), |receipt| receipt.status(intent))
}

async fn request<T: DeserializeOwned>(
    client: &PaseoClient,
    generation: PaseoGeneration,
    message: Value,
    response_type: &'static str,
) -> Result<T, CreationError> {
    let message = client
        .request_on(generation, message, response_type)
        .await?;
    Ok(serde_json::from_value::<Envelope<T>>(message)?.payload)
}

#[derive(Deserialize)]
struct Envelope<T> {
    payload: T,
}

#[derive(Deserialize)]
struct CreationResponse {
    creation: Option<Receipt>,
    error: Option<String>,
}

#[derive(Deserialize)]
struct ReceiptResponse {
    snapshot: Option<Receipt>,
    error: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Kind {
    Agent,
    Workspace,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Phase {
    Accepted,
    WorkspaceReady,
    AgentReady,
    PromptStarted,
    Completed,
    Failed,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Receipt {
    kind: Kind,
    idempotency_key: String,
    phase: Phase,
    workspace_id: Option<WorkspaceId>,
    agent_id: Option<CreatedAgent>,
    agent: Option<AgentSnapshot>,
    error: Option<String>,
    #[serde(default)]
    outcome_unknown: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AgentSnapshot {
    id: CreatedAgent,
    workspace_id: Option<WorkspaceId>,
}

impl Receipt {
    fn status(self, intent: &AgentCreation) -> Result<CreationStatus, CreationError> {
        if !matches!(self.kind, Kind::Agent)
            || self.idempotency_key != intent.key.to_string()
            || self.workspace_id.as_ref() != Some(&intent.workspace.workspace)
        {
            return Err(CreationError::MismatchedReceipt);
        }
        let agent = self
            .agent
            .map(|snapshot| {
                if self.agent_id.as_ref() == Some(&snapshot.id)
                    && snapshot
                        .workspace_id
                        .as_ref()
                        .is_none_or(|id| id == &intent.workspace.workspace)
                {
                    Ok(snapshot.id)
                } else {
                    Err(CreationError::MismatchedReceipt)
                }
            })
            .transpose()?;
        match self.phase {
            Phase::Accepted | Phase::WorkspaceReady | Phase::AgentReady | Phase::PromptStarted => {
                Ok(CreationStatus::Pending)
            }
            Phase::Completed if self.error.is_none() && !self.outcome_unknown => agent
                .map(CreationStatus::Created)
                .ok_or(CreationError::MismatchedReceipt),
            Phase::Completed => Err(CreationError::MismatchedReceipt),
            Phase::Failed => {
                let reason = self
                    .error
                    .unwrap_or_else(|| "The host reported that creation failed.".to_owned());
                Ok(if let Some(agent) = agent {
                    CreationStatus::Partial { agent, reason }
                } else if self.outcome_unknown {
                    CreationStatus::Unknown(reason)
                } else {
                    CreationStatus::Failed(reason)
                })
            }
        }
    }
}

#[cfg(test)]
mod tests;
