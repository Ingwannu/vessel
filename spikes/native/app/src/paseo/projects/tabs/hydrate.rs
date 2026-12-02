//! Validate saved tab identities and the startup selection on the current
//! authenticated client before any workspace-scoped page receives the path.

use std::collections::{HashMap, HashSet};

use gpui::Context;
use vessel_app_link::paseo::{
    agents,
    projects::{
        DirectoryError, ProjectDirectory, ProjectId, Workspace, WorkspaceId, lifecycle::Recovery,
        tabs_store::TabBookmark,
    },
    transport::{PaseoClient, PaseoGeneration},
};

use super::{WorkspaceTabs, connection};

struct Resolved {
    workspaces: Vec<Workspace>,
    archived: Vec<TabBookmark>,
    restore_agent: Option<String>,
}

impl WorkspaceTabs {
    pub(super) fn reload(&mut self, cx: &mut Context<'_, Self>) {
        let Some((directory, generation)) = self.directory() else {
            return;
        };
        let wanted = self.model.open.clone();
        let restore =
            self.restore_on_start
                .then(|| {
                    self.model.active.as_ref().and_then(|active| {
                        wanted.iter().find(|tab| &tab.workspace == active).cloned()
                    })
                })
                .flatten();
        let client = self.page.client.clone();
        self.error = None;
        let read = self.page.runtime.spawn(resolve(
            directory,
            client,
            generation,
            wanted,
            restore.clone(),
        ));
        self.hydration = Some(cx.spawn(async move |this, cx| {
            let result = match read.await {
                Ok(result) => result.map_err(|error| error.to_string()),
                Err(_) => Err("Reading workspace tabs stopped".to_owned()),
            };
            let _updated = this.update(cx, |this, cx| {
                if connection::is_current(&this.page.client, generation) {
                    this.hydration = None;
                    match result {
                        Ok(result) => this.apply_snapshot(result, restore.as_ref(), cx),
                        Err(error) => this.error = Some(error),
                    }
                    cx.notify();
                }
            });
        }));
        cx.notify();
    }

    fn apply_snapshot(
        &mut self,
        result: Resolved,
        restore: Option<&TabBookmark>,
        cx: &mut Context<'_, Self>,
    ) {
        for archived in result.archived {
            if self
                .model
                .open
                .iter()
                .any(|tab| tab.workspace == archived.workspace)
            {
                self.keep_archived(archived);
            }
        }
        self.resolved = result.workspaces;
        let restore_allowed = self.restore_on_start && self.page.may_restore_workspace(cx);
        self.restore_on_start = false;
        if restore_allowed
            && let Some(mark) = restore
            && self.model.active.as_ref() == Some(&mark.workspace)
            && let Some(workspace) = self.resolved.iter().find(|row| row.id == mark.workspace)
        {
            super::super::selection::restore_opened(
                &self.page.selection,
                workspace,
                result.restore_agent,
                cx,
            );
        } else if let Some(active) = &self.model.active
            && !self.resolved.iter().any(|row| &row.id == active)
        {
            // A verified empty directory is meaningful. Never infer membership
            // from old paths or take an agent from another workspace.
            if self.page.selection.read(cx).workspace_id.as_deref() == Some(active.as_str()) {
                super::super::selection::clear_workspace(&self.page.selection, cx);
            }
            self.model.active = None;
        }
        self.save(cx);
    }
}

async fn resolve(
    directory: ProjectDirectory,
    client: PaseoClient,
    generation: PaseoGeneration,
    wanted: Vec<TabBookmark>,
    restore: Option<TabBookmark>,
) -> Result<Resolved, DirectoryError> {
    let mut projects: HashMap<ProjectId, HashSet<WorkspaceId>> = HashMap::new();
    for tab in &wanted {
        let _new = projects
            .entry(tab.project.clone())
            .or_default()
            .insert(tab.workspace.clone());
    }
    let mut workspaces = Vec::with_capacity(wanted.len());
    for (project, ids) in projects {
        workspaces.extend(directory.find_workspaces(&project, &ids).await?);
    }
    let mut archived = Vec::new();
    for tab in wanted.into_iter().filter(|tab| {
        !workspaces
            .iter()
            .any(|workspace| workspace.id == tab.workspace)
    }) {
        if matches!(
            directory.inspect_recovery(&tab.workspace).await,
            Ok(Recovery::Recoverable { .. })
        ) {
            archived.push(tab);
        }
    }
    let restore_agent = if let Some(mark) =
        restore.filter(|mark| workspaces.iter().any(|row| row.id == mark.workspace))
    {
        validated_agent(&client, generation, &mark).await
    } else {
        None
    };
    Ok(Resolved {
        workspaces,
        archived,
        restore_agent,
    })
}

async fn validated_agent(
    client: &PaseoClient,
    generation: PaseoGeneration,
    mark: &TabBookmark,
) -> Option<String> {
    let id = mark.agent.as_deref()?;
    let agent = agents::fetch_agent(client, generation, id)
        .await
        .ok()?
        .agent?;
    (agent.archived_at.is_none() && agent.workspace_id.as_deref() == Some(mark.workspace.as_str()))
        .then_some(agent.id)
}
