//! Recheck membership against the same node before sending the exact write.

use super::{Answer, Request};
use crate::{Event, State, connections::SelectedConnection};
use std::time::Duration;
use vessel_proto::registry::{GetRegistry, RenameWorkspace, WorkspaceLifecycle, WorkspaceResource};

impl State {
    pub(crate) async fn workspace_title(&self, request: Request) {
        let Ok(connection) = self.selected_connection(&request.target.connection) else {
            self.emit(Event::WorkspaceTitle(request.refused())).await;
            return;
        };
        let events = self.events.clone();
        drop(tokio::spawn(async move {
            let confirmed =
                tokio::time::timeout(Duration::from_secs(15), write(&connection, &request))
                    .await
                    .unwrap_or(false);
            let answer = Answer {
                request,
                guard: confirmed.then(|| connection.delivery_guard()),
            };
            let _closed = events.send(Event::WorkspaceTitle(answer)).await;
        }));
    }
}

async fn write(connection: &SelectedConnection, request: &Request) -> bool {
    let target = &request.target;
    let Ok(snapshot) = connection.call(GetRegistry::default()).await else {
        return false;
    };
    if snapshot.node != target.connection.node()
        || snapshot.owner(WorkspaceResource::Session {
            session: target.session,
        }) != Some(target.workspace)
        || !snapshot.workspaces.iter().any(|row| {
            row.id == target.workspace && matches!(row.lifecycle, WorkspaceLifecycle::Active)
        })
    {
        return false;
    }
    connection
        .call(RenameWorkspace {
            workspace: target.workspace,
            title: request.title.clone(),
        })
        .await
        .is_ok_and(|saved| saved.id == target.workspace && saved.title == request.title)
}
