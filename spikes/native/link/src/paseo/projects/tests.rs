//! Pinned TS schema projections that protect empty workspace and cursor behavior.

use std::fmt::Debug;

use serde_json::json;

use super::{ProjectId, WorkspaceCursor, wire};

fn check<T: Debug + PartialEq>(case: &str, actual: &T, expected: &T) -> Result<(), String> {
    if actual == expected {
        Ok(())
    } else {
        Err(format!("{case}: expected {expected:?}, got {actual:?}"))
    }
}

#[test]
fn workspace_pages_keep_their_filter_sort_and_opaque_cursor() -> Result<(), String> {
    let project = ProjectId::try_from("project-one".to_owned())?;
    let (first, response) = wire::Request::Workspaces {
        project: &project,
        cursor: None,
    }
    .encode();
    check(
        "Workspace reply kind",
        &response,
        &"fetch_workspaces_response",
    )?;
    check(
        "First workspace page",
        &first,
        &json!({
            "type": "fetch_workspaces_request",
            "filter": { "projectId": "project-one" },
            "sort": [{ "key": "name", "direction": "asc" }],
            "page": { "limit": 50 }
        }),
    )?;
    let cursor = WorkspaceCursor::try_from("opaque+/==".to_owned())?;
    let (more, _) = wire::Request::Workspaces {
        project: &project,
        cursor: Some(&cursor),
    }
    .encode();
    check(
        "Workspace continuation",
        &more,
        &json!({
            "type": "fetch_workspaces_request",
            "filter": { "projectId": "project-one" },
            "sort": [{ "key": "name", "direction": "asc" }],
            "page": { "limit": 50, "cursor": "opaque+/==" }
        }),
    )
}

#[test]
fn open_response_contains_workspace_identity_without_an_agent() -> Result<(), String> {
    let reply: wire::Response<wire::OpenProject> = serde_json::from_value(json!({
        "type": "open_project_response",
        "payload": {
            "requestId": "request-one",
            "error": null,
            "workspace": {
                "id": "wks_0123456789abcdef",
                "name": "worktree",
                "projectId": "project-one",
                "projectDisplayName": "Project",
                "projectRootPath": "C:\\Projects\\project",
                "workspaceDirectory": "C:\\Worktrees\\one",
                "workspaceKind": "worktree",
                "status": "done"
            }
        }
    }))
    .map_err(|source| source.to_string())?;
    let projection = reply.payload.workspace.map(wire::WireWorkspace::resolve);
    check(
        "Agentless workspace identity",
        &projection.as_ref().map(|workspace| workspace.id.as_str()),
        &Some("wks_0123456789abcdef"),
    )?;
    check(
        "Agentless worktree directory",
        &projection
            .as_ref()
            .map(|workspace| workspace.directory.as_str()),
        &Some("C:\\Worktrees\\one"),
    )
}

#[test]
fn legacy_workspace_without_directory_uses_daemon_project_root() -> Result<(), String> {
    let reply: wire::Response<wire::Workspaces> = serde_json::from_value(json!({
        "type": "fetch_workspaces_response",
        "payload": {
            "requestId": "request-two",
            "entries": [{
                "id": "wks_0123456789abcdef",
                "name": "folder",
                "projectId": "project-one",
                "projectDisplayName": "Folder",
                "projectRootPath": "/tmp/folder",
                "workspaceKind": "directory",
                "status": "done"
            }],
            "pageInfo": { "hasMore": false, "nextCursor": null, "prevCursor": null }
        }
    }))
    .map_err(|source| source.to_string())?;
    let mut entries = reply
        .payload
        .entries
        .into_iter()
        .map(wire::WireWorkspace::resolve);
    check(
        "Legacy workspace directory fallback",
        &entries
            .next()
            .as_ref()
            .map(|workspace| workspace.directory.as_str()),
        &Some("/tmp/folder"),
    )
}
