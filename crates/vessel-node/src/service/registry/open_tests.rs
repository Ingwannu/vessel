//! Original-host binding is checked before resolving the selected directory.

use std::path::Path;

use vessel_client::CallError;
use vessel_harness::{HarnessEnv, Lookup};
use vessel_proto::registry::{
    OPEN_PROJECT_WORKSPACE_PROTOCOL, OpenProjectWorkspace, WorkspaceLifecycle,
};
use vessel_proto::{ErrorCode, Handler as _, Method, Scope, SessionId};
use vessel_store::DataDir;

use crate::principal::Principal;
use crate::{Config, Node};

use super::restore_tests::{archived_workspace, connect, seed_repo};

async fn local_node(root: &Path) -> Node {
    std::fs::create_dir_all(root.join("home")).unwrap();
    let mut config = Config::new(
        DataDir::new(root.join("data")),
        HarnessEnv::new(root.join("home")),
    );
    config.bind = None;
    Node::start(config).await.unwrap()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn compat_open_refuses_another_admitted_host_and_preserves_both_registries() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("shared-fixture-path");
    std::fs::create_dir(&path).unwrap();
    let path = std::fs::canonicalize(path).unwrap();
    let node = local_node(&temp.path().join("first")).await;
    let other = local_node(&temp.path().join("second")).await;
    let (operator, client, first) = connect(&node).await;
    let (wrong_operator, other_client, second) = connect(&other).await;
    let request = OpenProjectWorkspace {
        node: client.node().id,
        path: path.clone(),
    };
    assert_ne!(request.node, other_client.node().id);
    let wrong = other
        .secure
        .service
        .open_project_workspace(&wrong_operator, request.clone())
        .await
        .unwrap_err();
    assert_eq!(wrong.code, ErrorCode::Conflict);
    let other_service = &other.secure.service.0;
    assert!(
        other_service
            .workspaces
            .list_projects()
            .await
            .projects
            .is_empty()
    );
    assert!(
        other_service
            .sessions
            .store()
            .workspace_registry()
            .await
            .unwrap()
            .workspaces
            .is_empty()
    );

    let agent = operator.acting_as(Principal::Agent {
        node: request.node,
        session: SessionId::random(),
        scopes: vec![Scope::Operate],
    });
    let refused = node
        .secure
        .service
        .open_project_workspace(&agent, request.clone())
        .await
        .unwrap_err();
    assert_eq!(refused.code, ErrorCode::Forbidden);

    let opened = if OPEN_PROJECT_WORKSPACE_PROTOCOL.is_some() {
        client.call(request.clone()).await.unwrap()
    } else {
        assert!(matches!(
            client.call(request.clone()).await,
            Err(CallError::UnassignedProtocol {
                method: Method::OpenProjectWorkspace
            }),
        ));
        node.secure
            .service
            .open_project_workspace(&operator, request.clone())
            .await
            .unwrap()
    };
    let retry = node
        .secure
        .service
        .open_project_workspace(&operator, request)
        .await
        .unwrap();
    assert_eq!(retry, opened);
    let first_service = &node.secure.service.0;
    assert_eq!(
        first_service
            .workspaces
            .list_projects()
            .await
            .projects
            .len(),
        1
    );
    assert_eq!(
        first_service
            .sessions
            .store()
            .workspace_registry()
            .await
            .unwrap()
            .workspaces,
        [opened]
    );

    drop((operator, wrong_operator, client, other_client));
    first.await.unwrap();
    second.await.unwrap();
    node.stop().await.unwrap();
    other.stop().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn compat_open_restores_the_exact_retained_managed_checkout_without_a_twin() {
    let temp = tempfile::tempdir().unwrap();
    let project = temp.path().join("project");
    let home = temp.path().join("home");
    std::fs::create_dir(&home).unwrap();
    let git = which::which("git").unwrap();
    seed_repo(&git, temp.path(), &project);
    let project = std::fs::canonicalize(project).unwrap();
    let mut config = Config::new(
        DataDir::new(temp.path().join("data")),
        HarnessEnv::new(home),
    );
    config.bind = None;
    config.harness_lookup = Lookup::new([git.parent().unwrap().to_path_buf()]);
    let node = Node::start(config).await.unwrap();
    let (operator, client, serving) = connect(&node).await;
    let guarded = &node.secure.service;
    let archived = archived_workspace(&guarded.0, &project).await;
    let file = archived.path.join("sentinel.txt");
    let original = std::fs::read(&file).unwrap();
    let request = OpenProjectWorkspace {
        node: client.node().id,
        path: archived.path.clone(),
    };
    let (first, retry) = tokio::join!(
        guarded.open_project_workspace(&operator, request.clone()),
        guarded.open_project_workspace(&operator, request),
    );
    let first = first.unwrap();
    assert_eq!(retry.unwrap(), first);
    let mut expected = archived;
    expected.lifecycle = WorkspaceLifecycle::Active;
    expected.revision = expected.revision.next().unwrap();
    assert_eq!(first, expected);
    assert_eq!(std::fs::read(file).unwrap(), original);
    assert_eq!(
        guarded
            .0
            .sessions
            .store()
            .workspace_registry()
            .await
            .unwrap()
            .workspaces,
        [expected]
    );

    drop((operator, client));
    serving.await.unwrap();
    node.stop().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn local_workspace_restore_uses_its_archived_revision_and_retains_the_directory() {
    use vessel_proto::registry::{RestoreWorkspace, WorkspaceBacking};
    use vessel_store::WorkspaceArchivePurpose;

    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("local-project");
    std::fs::create_dir(&path).unwrap();
    let sentinel = path.join("sentinel");
    std::fs::write(&sentinel, b"retained").unwrap();
    let node = local_node(&temp.path().join("node")).await;
    let (operator, client, serving) = connect(&node).await;
    let service = &node.secure.service.0;
    let request = OpenProjectWorkspace {
        node: client.node().id,
        path: std::fs::canonicalize(path).unwrap(),
    };
    let initial = service
        .open_project_workspace(&operator, request.clone())
        .await
        .unwrap();
    assert_eq!(initial.backing, WorkspaceBacking::Local);
    let _archived = service
        .workspaces
        .archive_workspace(
            initial.id,
            initial.revision,
            WorkspaceArchivePurpose::Explicit,
            None,
            service,
        )
        .await
        .unwrap();
    let archived = service
        .sessions
        .store()
        .registry_workspace(initial.id)
        .await
        .unwrap()
        .unwrap()
        .descriptor;
    assert!(matches!(
        archived.lifecycle,
        WorkspaceLifecycle::Archived { .. }
    ));
    let restore = RestoreWorkspace {
        node: request.node,
        workspace: archived.id,
        expected: archived.revision,
    };
    for params in [
        RestoreWorkspace {
            node: vessel_proto::NodeId::random(),
            ..restore.clone()
        },
        RestoreWorkspace {
            expected: initial.revision,
            ..restore.clone()
        },
    ] {
        assert_eq!(
            client.call(params).await.unwrap_err().code(),
            Some(ErrorCode::Conflict)
        );
    }
    assert_eq!(std::fs::read(&sentinel).unwrap(), b"retained");
    let _ack = client.call(restore).await.unwrap();
    let active = service
        .open_project_workspace(&operator, request.clone())
        .await
        .unwrap();
    assert_eq!(active.id, initial.id);
    assert_eq!(active.project, initial.project);
    assert_eq!(Some(active.revision), archived.revision.next());
    assert!(matches!(active.lifecycle, WorkspaceLifecycle::Active));

    let _archived = service
        .workspaces
        .archive_workspace(
            active.id,
            active.revision,
            WorkspaceArchivePurpose::Explicit,
            None,
            service,
        )
        .await
        .unwrap();
    let (one, two) = tokio::join!(
        service.open_project_workspace(&operator, request.clone()),
        service.open_project_workspace(&operator, request),
    );
    let one = one.unwrap();
    assert_eq!(two.unwrap(), one);
    assert_eq!(one.id, initial.id);
    let snapshot = service.sessions.store().workspace_registry().await.unwrap();
    assert_eq!(snapshot.workspaces, [one]);
    assert!(snapshot.memberships.is_empty());
    assert_eq!(std::fs::read(&sentinel).unwrap(), b"retained");
    drop((operator, client));
    serving.await.unwrap();
    node.stop().await.unwrap();
}
