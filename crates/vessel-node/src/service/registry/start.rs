//! Start admission fences the same archive and restore lifecycle as scheduled starts.

use super::{Connection, NodeService, wire};
use vessel_proto::registry::{CreateWorkspaceSession, WorkspaceLifecycle, WorkspaceResource};
use vessel_proto::workspace::{SessionPlace, WorkspaceRoot};
use vessel_proto::{ErrorCode, SessionId, SessionInfo, WireError};

impl NodeService {
    pub(crate) async fn create_workspace_session(
        &self,
        connection: &Connection,
        request: CreateWorkspaceSession,
    ) -> Result<SessionInfo, WireError> {
        if request.node != self.links.node() {
            return Err(conflict());
        }
        let mut spec = *request.spec;
        if spec.cwd.is_some() || spec.place.is_some() {
            return Err(WireError::new(
                ErrorCode::InvalidRequest,
                "the workspace supplies the chat's placement",
            ));
        }
        let record = self.registry_record(request.workspace).await?;
        let descriptor = record.descriptor;
        if descriptor.lifecycle != WorkspaceLifecycle::Active
            || descriptor.revision != request.expected
            || descriptor.root() != request.root
        {
            return Err(conflict());
        }
        spec.place = Some(Box::new(match request.root {
            WorkspaceRoot::Project { project } => SessionPlace::Project { project, dir: None },
            WorkspaceRoot::Worktree { worktree } => SessionPlace::Worktree { worktree },
        }));
        crate::label_ingress::spec(&spec)?;
        let principal = connection.principal();
        self.check_new_spec(principal, &spec).await?;
        self.sessions
            .inherit_listing(&mut spec, self.local_creator(principal))
            .await
            .map_err(|error| super::super::wire(&error))?;

        let session = SessionId::random();
        let store = self.sessions.store();
        let lease = store
            .claim_registry_start(
                request.workspace,
                WorkspaceResource::Session { session },
                request.expected,
            )
            .await
            .map_err(|error| wire(&error))?;
        let created = self
            .create_starting(principal, spec, (None, None), None, None, Some(&lease))
            .await;
        if created.is_ok() {
            store.complete_registry_start(lease).await
        } else {
            // Do not let a failed durable write permit archive to race a live actor.
            if let Some(handle) = self.sessions.live(session) {
                let _ended = handle.ended().await;
            }
            store.fail_registry_start(lease).await
        }
        .map_err(|error| WireError::new(ErrorCode::Internal, error.to_string()))?;
        let info = created?;
        self.arm_session_title(&info);
        Ok(info)
    }
}

fn conflict() -> WireError {
    WireError::new(
        ErrorCode::Conflict,
        "the observed workspace placement changed",
    )
}
