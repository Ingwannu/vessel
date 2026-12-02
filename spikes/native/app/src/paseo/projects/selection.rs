//! Translate authenticated directory IDs into the shell's shared selection.
//! Workspace dependents reset only when their actual routing key changes.

use gpui::{App, Entity};
use vessel_app_link::paseo::projects::{ProjectId, Workspace};

use crate::paseo::Selection;

/// Select a registered project and drop the previous project's dependent selection.
pub(in crate::paseo) fn select_project(
    selection: &Entity<Selection>,
    project: &ProjectId,
    cx: &mut App,
) {
    selection.update(cx, |state, cx| {
        if state.project_id.as_deref() != Some(project.as_str()) {
            *state = Selection {
                project_id: Some(project.as_str().to_owned()),
                ..Selection::default()
            };
            cx.notify();
        }
    });
}

/// Reuse an authenticated directory open from any desktop entry point.
pub(in crate::paseo) fn select_opened(
    selection: &Entity<Selection>,
    workspace: &Workspace,
    cx: &mut App,
) {
    selection.update(cx, |state, cx| {
        if state.project_id.as_deref() != Some(workspace.project.id.as_str())
            || state.workspace_id.as_deref() != Some(workspace.id.as_str())
            || state.workspace_cwd.as_deref() != Some(workspace.directory.as_str())
        {
            *state = Selection {
                project_id: Some(workspace.project.id.as_str().to_owned()),
                workspace_id: Some(workspace.id.as_str().to_owned()),
                workspace_cwd: Some(workspace.directory.as_str().to_owned()),
                ..Selection::default()
            };
            cx.notify();
        }
    });
}

/// A startup bookmark supplies an agent only after the same daemon validates its workspace.
pub(super) fn restore_opened(
    selection: &Entity<Selection>,
    workspace: &Workspace,
    agent_id: Option<String>,
    cx: &mut App,
) {
    selection.update(cx, |state, cx| {
        *state = Selection {
            project_id: Some(workspace.project.id.as_str().to_owned()),
            workspace_id: Some(workspace.id.as_str().to_owned()),
            workspace_cwd: Some(workspace.directory.as_str().to_owned()),
            agent_id,
        };
        cx.notify();
    });
}

pub(super) fn clear_project(selection: &Entity<Selection>, cx: &mut App) {
    selection.update(cx, |state, cx| {
        if *state != Selection::default() {
            *state = Selection::default();
            cx.notify();
        }
    });
}

pub(super) fn clear_workspace(selection: &Entity<Selection>, cx: &mut App) {
    selection.update(cx, |state, cx| {
        if state.workspace_id.take().is_some() {
            state.workspace_cwd = None;
            state.agent_id = None;
            cx.notify();
        }
    });
}
