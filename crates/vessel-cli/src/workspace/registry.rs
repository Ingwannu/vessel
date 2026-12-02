//! Inspect and change workspaces through the selected node's canonical registry.

use std::fmt::Write as _;

use vessel_proto::registry::{
    GetWorkspace, ListWorkspaces, OpenProjectWorkspace, RenameWorkspace, WorkspaceBacking,
    WorkspaceDescriptor, WorkspaceLifecycle, WorkspaceList, WorkspaceVisibility,
    WorkspaceVisibilityFilter,
};

use crate::args::{Target, WorkspaceCommand};
use crate::connect::connect;
use crate::error::CliError;

/// Print the record or list with the identity of the node that answered.
pub(crate) async fn command(target: &Target, command: WorkspaceCommand) -> Result<(), CliError> {
    let client = connect(target).await?.client;
    let mut text = format!("Node {}\n", client.node().id);
    match command {
        WorkspaceCommand::List {
            background,
            archived,
        } => {
            let (lifecycle, empty) = if archived {
                (WorkspaceList::Archived, "No matching archived workspaces\n")
            } else {
                (WorkspaceList::Active, "No matching active workspaces\n")
            };
            let request = ListWorkspaces {
                lifecycle,
                visibility: if background {
                    WorkspaceVisibilityFilter::All
                } else {
                    WorkspaceVisibilityFilter::Foreground
                },
                ..ListWorkspaces::default()
            };
            let records = client.call(request).await?;
            if records.is_empty() {
                text.push_str(empty);
            }
            for record in records {
                write_record(&mut text, &record.workspace, false)?;
            }
        }
        WorkspaceCommand::Show { workspace } => {
            let record = client
                .call(GetWorkspace {
                    workspace,
                    changed_from: None,
                })
                .await?;
            write_record(&mut text, &record.workspace, true)?;
        }
        WorkspaceCommand::Open {
            path,
            expected_node,
        } => {
            let opened = client
                .call(OpenProjectWorkspace {
                    node: expected_node,
                    path,
                })
                .await?;
            write_record(&mut text, &opened, true)?;
        }
        WorkspaceCommand::Restore {
            workspace,
            expected_node,
            at_revision,
        } => {
            let _ack = client
                .call(vessel_proto::registry::RestoreWorkspace {
                    node: expected_node,
                    workspace,
                    expected: at_revision,
                })
                .await?;
            writeln!(text, "Restored workspace {workspace}")?;
        }
        WorkspaceCommand::Rename {
            workspace,
            title,
            reset,
        } => {
            let title = if reset { None } else { title };
            let saved = client.call(RenameWorkspace { workspace, title }).await?;
            write_record(&mut text, &saved, false)?;
        }
    }
    super::out(&text).await
}

fn write_record(
    text: &mut String,
    workspace: &WorkspaceDescriptor,
    show_revision: bool,
) -> std::fmt::Result {
    let lifecycle = match workspace.lifecycle {
        WorkspaceLifecycle::Active => "active",
        WorkspaceLifecycle::Archiving { .. } => "archiving",
        WorkspaceLifecycle::Restoring { .. } => "restoring",
        WorkspaceLifecycle::Archived { .. } => "archived",
    };
    let visibility = match workspace.visibility {
        WorkspaceVisibility::Foreground => "foreground",
        WorkspaceVisibility::Background => "background",
    };
    writeln!(text, "\nWorkspace {}", workspace.id)?;
    if let Some(title) = &workspace.title {
        writeln!(text, "  Title       {title}")?;
    } else {
        writeln!(text, "  Title       (no override)")?;
    }
    writeln!(text, "  Project     {}", workspace.project)?;
    writeln!(text, "  Path        {}", workspace.path.display())?;
    writeln!(text, "  State       {lifecycle}, {visibility}")?;
    if show_revision || matches!(workspace.lifecycle, WorkspaceLifecycle::Archived { .. }) {
        writeln!(text, "  Revision    {}", workspace.revision.get())?;
    }
    match workspace.backing {
        WorkspaceBacking::Local => writeln!(text, "  Backing     local"),
        WorkspaceBacking::Managed { worktree } => {
            writeln!(text, "  Backing     worktree {worktree}")
        }
    }
}
