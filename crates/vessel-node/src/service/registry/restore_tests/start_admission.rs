//! Reject obsolete placement and older peers without starting a provider.
use super::*;
use vessel_proto::registry::{CreateWorkspaceSession, WORKSPACE_SESSION_PROTOCOL};
use vessel_proto::workspace::WorkspaceRoot;
use vessel_proto::{HarnessKind, SessionMode, SessionSpec};

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn workspace_chat_start_refuses_wrong_host_root_revision_and_principal() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("project");
    let git = which::which("git").unwrap();
    seed_repo(&git, temp.path(), &root);
    let mut config = Config::new(
        DataDir::new(temp.path().join("data")),
        HarnessEnv::new(temp.path().join("home")),
    );
    config.bind = None;
    config.harness_lookup = Lookup::new([git.parent().unwrap().to_path_buf()]);
    let node = Node::start(config).await.unwrap();
    let (operator, client, serving) = connect(&node).await;
    let guarded = &node.secure.service;
    let archived = archived_workspace(&guarded.0, &root).await;
    let _restored = guarded
        .restore_ordinary_workspace(
            &operator,
            RestoreWorkspace {
                workspace: archived.id,
                node: client.node().id,
                expected: archived.revision,
            },
        )
        .await
        .unwrap();
    let active = guarded
        .0
        .registry_record(archived.id)
        .await
        .unwrap()
        .descriptor;
    let request = CreateWorkspaceSession {
        node: client.node().id,
        workspace: active.id,
        root: active.root(),
        expected: active.revision,
        spec: Box::new(SessionSpec::new(
            HarnessKind::Codex,
            SessionMode::Structured {
                model: None,
                resume: None,
                options: Vec::new(),
            },
        )),
    };
    let agent = operator.acting_as(Principal::Agent {
        node: request.node,
        session: SessionId::random(),
        scopes: vec![Scope::Operate],
    });
    let error = guarded
        .create_workspace_session(&agent, request.clone())
        .await
        .unwrap_err();
    assert_eq!(error.code, ErrorCode::Forbidden);
    for wrong in [
        CreateWorkspaceSession {
            node: NodeId::random(),
            ..request.clone()
        },
        CreateWorkspaceSession {
            expected: archived.revision,
            ..request.clone()
        },
        CreateWorkspaceSession {
            root: WorkspaceRoot::Project {
                project: active.project,
            },
            ..request.clone()
        },
    ] {
        let error = guarded
            .create_workspace_session(&operator, wrong)
            .await
            .unwrap_err();
        assert_eq!(error.code, ErrorCode::Conflict);
    }
    if WORKSPACE_SESSION_PROTOCOL.is_none() {
        assert!(matches!(
            client.call(request).await,
            Err(CallError::UnassignedProtocol {
                method: Method::CreateWorkspaceSession,
            })
        ));
    }
    assert_record_and_sentinel(&guarded.0, &active).await;
    assert!(
        guarded
            .0
            .sessions
            .store()
            .pending_registry_starts(active.id)
            .await
            .unwrap()
            .is_empty()
    );
    drop((operator, client));
    serving.await.unwrap();
    node.stop().await.unwrap();
}
