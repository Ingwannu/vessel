use serde_json::json;
use uuid::Uuid;

use super::{Receipt, encode};
use crate::paseo::projects::{
    DirectoryPath, ProjectId, WorkspaceId,
    creation::{
        AgentCreation, CreationError, CreationStatus, LaunchWorkspace, catalog::LaunchOptions,
    },
};

fn intent() -> Result<AgentCreation, &'static str> {
    Ok(AgentCreation {
        workspace: LaunchWorkspace {
            project: ProjectId::try_from("project-fixture".to_owned())?,
            workspace: WorkspaceId::try_from("wks_0123456789abcdef".to_owned())?,
            directory: DirectoryPath::try_from("C:\\worktree".to_owned())?,
        },
        key: Uuid::nil(),
        options: LaunchOptions::default(),
        title: Some("Draft title".to_owned()),
        prompt: Some("Original draft\n".to_owned()),
    })
}

fn require(condition: bool, message: &'static str) -> Result<(), &'static str> {
    condition.then_some(()).ok_or(message)
}

#[test]
fn creation_wire_keeps_the_attempt_identity_and_exact_workspace() -> Result<(), String> {
    let intent = intent()?;
    let request = encode(&intent).map_err(|source| source.to_string())?;
    let retry = encode(&intent).map_err(|source| source.to_string())?;
    require(request == retry, "The retry changed the frozen request")?;
    require(
        request.get("type") == Some(&json!("agent.create.request")),
        "Wrong agent creation request kind",
    )?;
    require(
        request.get("workspaceId") == Some(&json!("wks_0123456789abcdef")),
        "The request changed the selected workspace ID",
    )?;
    require(
        request.pointer("/config/cwd") == Some(&json!("C:\\worktree")),
        "The request changed the checkout directory",
    )?;
    require(
        request.get("initialPrompt") == Some(&json!("Original draft\n")),
        "The request changed the original draft",
    )?;
    require(
        request.get("clientMessageId") == request.get("idempotencyKey"),
        "The initial message ID diverged from the attempt key",
    )?;
    require(
        request.get("agentId").is_none(),
        "The daemon assigns the agent ID",
    )?;
    Ok(())
}

fn receipt(phase: &str, workspace: &str, failure: Option<&str>) -> serde_json::Result<Receipt> {
    serde_json::from_value(json!({
        "kind": "agent",
        "idempotencyKey": Uuid::nil().to_string(),
        "phase": phase,
        "workspaceId": workspace,
        "agentId": "confirmed-agent-id",
        "agent": { "id": "confirmed-agent-id", "workspaceId": workspace },
        "error": failure,
    }))
}

#[test]
fn creation_navigates_only_to_a_confirmed_workspace_agent() -> Result<(), String> {
    let intent = intent()?;
    let expected = intent.workspace.workspace.as_str();
    let complete = receipt("completed", expected, None)
        .map_err(|source| source.to_string())?
        .status(&intent)
        .map_err(|source| source.to_string())?;
    require(
        matches!(complete, CreationStatus::Created(agent) if agent.as_str() == "confirmed-agent-id"),
        "The completed receipt did not confirm the expected agent",
    )?;
    let wrong_workspace = receipt("completed", "other-workspace", None)
        .map_err(|source| source.to_string())?
        .status(&intent);
    require(
        matches!(wrong_workspace, Err(CreationError::MismatchedReceipt)),
        "The receipt for a different workspace was not rejected",
    )?;
    let partial = receipt("failed", expected, Some("prompt failed"))
        .map_err(|source| source.to_string())?
        .status(&intent)
        .map_err(|source| source.to_string())?;
    require(
        matches!(partial, CreationStatus::Partial { agent, reason } if agent.as_str() == "confirmed-agent-id" && reason == "prompt failed"),
        "The partial receipt did not preserve the confirmed ID and prompt error",
    )?;
    Ok(())
}
