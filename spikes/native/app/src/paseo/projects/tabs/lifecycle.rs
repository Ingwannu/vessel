//! Archive and restore are selected-host daemon operations. Local bookmarks
//! only remember IDs, and neither operation equips a tab without a fresh read.

use std::collections::{HashMap, HashSet};

use gpui::{Context, Task};
use vessel_app_link::paseo::projects::{
    DirectoryError, ProjectDirectory, Workspace, WorkspaceId,
    lifecycle::{ArchiveRisk, Recovery},
    tabs_store::{MAX_TABS, TabBookmark},
};

use super::{WorkspaceTabs, connection};
use crate::paseo::Selection;

#[derive(Default)]
pub(super) struct Lifecycle {
    pub(super) archived_open: bool,
    pub(super) names: HashMap<WorkspaceId, String>,
    pub(super) panel: Option<Panel>,
    pub(super) pending: Option<Task<()>>,
    pub(super) message: Option<String>,
}

pub(super) enum Panel {
    Archive {
        target: Workspace,
        risk: ArchiveRisk,
    },
    Recovery {
        mark: TabBookmark,
        state: Recovery,
    },
}

pub(super) enum Request {
    Risk(Workspace),
    Archive {
        target: Workspace,
        risk: ArchiveRisk,
    },
    Inspect(TabBookmark),
    Restore(TabBookmark),
}

enum Reply {
    Panel(Panel),
    Archived(Workspace),
    Restored(Workspace),
}

impl Lifecycle {
    pub(super) fn disconnected(&mut self) {
        if self.pending.take().is_some() {
            self.message = Some(
                "Host connection changed. Refresh to check this workspace before trying again."
                    .to_owned(),
            );
        }
        self.panel = None;
    }

    pub(super) fn clear_confirmation(&mut self) {
        self.panel = None;
    }
}

impl WorkspaceTabs {
    pub(super) fn ask_lifecycle(&mut self, request: Request, cx: &mut Context<'_, Self>) {
        let Some((directory, generation)) = self.directory() else {
            return;
        };
        if self.lifecycle.pending.is_some() {
            return;
        }
        let origin = self.page.selection.read(cx).clone();
        if matches!(&request, Request::Archive { target, .. } if origin.workspace_id.as_deref() != Some(target.id.as_str()))
        {
            return;
        }
        self.lifecycle.message = None;
        self.lifecycle.panel = None;
        let job = self.page.runtime.spawn(run(directory, request));
        self.lifecycle.pending = Some(cx.spawn(async move |this, cx| {
            let result = match job.await {
                Ok(result) => result.map_err(|error| error.to_string()),
                Err(_) => {
                    Err("Workspace operation stopped. Refresh before trying again.".to_owned())
                }
            };
            let _updated = this.update(cx, |this, cx| {
                if connection::is_current(&this.page.client, generation) {
                    this.lifecycle.pending = None;
                    match result {
                        Ok(reply) => this.apply_lifecycle(reply, &origin, cx),
                        Err(error) => this.lifecycle.message = Some(error),
                    }
                    cx.notify();
                }
            });
        }));
        cx.notify();
    }

    fn apply_lifecycle(&mut self, reply: Reply, origin: &Selection, cx: &mut Context<'_, Self>) {
        match reply {
            Reply::Panel(panel) if origin == self.page.selection.read(cx) => {
                self.lifecycle.panel = Some(panel);
            }
            Reply::Panel(_) => {}
            Reply::Archived(workspace) => {
                self.remove_open_tab(&workspace.id, cx);
                let _previous = self
                    .lifecycle
                    .names
                    .insert(workspace.id.clone(), workspace.name);
                self.keep_archived(TabBookmark {
                    project: workspace.project.id,
                    workspace: workspace.id,
                    agent: None,
                });
                self.lifecycle.archived_open = true;
                self.lifecycle.message = Some("Workspace archived".to_owned());
                self.save(cx);
                self.reload(cx);
            }
            Reply::Restored(workspace) => {
                self.model
                    .archived
                    .retain(|mark| mark.workspace != workspace.id);
                let _archived_name = self.lifecycle.names.remove(&workspace.id);
                self.lifecycle.message = Some("Workspace restored".to_owned());
                if origin == self.page.selection.read(cx) {
                    super::super::select_opened(&self.page.selection, &workspace, cx);
                }
                self.save(cx);
                self.reload(cx);
            }
        }
    }

    pub(super) fn keep_archived(&mut self, mark: TabBookmark) {
        self.model
            .open
            .retain(|row| row.workspace != mark.workspace);
        self.model
            .archived
            .retain(|row| row.workspace != mark.workspace);
        self.model.archived.truncate(MAX_TABS.saturating_sub(1));
        self.model.archived.insert(0, mark);
    }
}

async fn run(directory: ProjectDirectory, request: Request) -> Result<Reply, DirectoryError> {
    match request {
        Request::Risk(target) => {
            let target = current(&directory, &target).await?;
            let risk = directory.archive_risk(&target).await?;
            Ok(Reply::Panel(Panel::Archive { target, risk }))
        }
        Request::Archive { target, risk } => {
            let fresh = current(&directory, &target).await?;
            let updated = directory.archive_risk(&fresh).await?;
            if fresh.directory != target.directory || updated != risk {
                return Ok(Reply::Panel(Panel::Archive {
                    target: fresh,
                    risk: updated,
                }));
            }
            directory.archive_workspace(&target.id).await?;
            Ok(Reply::Archived(target))
        }
        Request::Inspect(mark) => {
            let state = directory.inspect_recovery(&mark.workspace).await?;
            Ok(Reply::Panel(Panel::Recovery { mark, state }))
        }
        Request::Restore(mark) => {
            directory.restore_workspace(&mark.workspace).await?;
            let workspace = directory
                .find_workspaces(&mark.project, &HashSet::from([mark.workspace]))
                .await?
                .pop()
                .ok_or_else(|| {
                    DirectoryError::Refused(
                        "Workspace restored. Refresh Projects to open it.".to_owned(),
                    )
                })?;
            Ok(Reply::Restored(workspace))
        }
    }
}

async fn current(
    directory: &ProjectDirectory,
    workspace: &Workspace,
) -> Result<Workspace, DirectoryError> {
    directory
        .find_workspaces(
            &workspace.project.id,
            &HashSet::from([workspace.id.clone()]),
        )
        .await?
        .pop()
        .ok_or_else(|| DirectoryError::Refused("This workspace is no longer active.".to_owned()))
}
