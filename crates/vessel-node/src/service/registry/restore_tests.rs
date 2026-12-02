//! The secured handler owns restore admission, including before wire activation.

use std::{num::NonZeroUsize, path::Path, process::Command, sync::Arc};

use tokio::{sync::oneshot, task::JoinHandle};
use tokio_util::sync::CancellationToken;
use vessel_client::{CallError, NodeClient};
use vessel_harness::{HarnessEnv, Lookup};
use vessel_proto::registry::{
    RegistryRevision, RestoreWorkspace, WORKSPACE_RESTORE_PROTOCOL, WorkspaceAutomation,
    WorkspaceDescriptor, WorkspaceIsolation, WorkspaceLifecycle, WorkspaceVisibility,
};
use vessel_proto::workspace::{SetupChoice, WorktreeBranch};
use vessel_proto::{
    Ack, ClientInfo, Creator, DeviceId, ErrorCode, Handler as _, Method, NodeId, Scope, SessionId,
    WorkspaceId,
};
use vessel_rpc::{ClientConfig, Server, memory};
use vessel_store::{DataDir, WorkspaceProvision};

use crate::principal::Principal;
use crate::service::{Connection, NodeService};
use crate::{Config, Node};

mod older_peer;
mod start_admission;

const SENTINEL: &str = "tracked fixture bytes\n";

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn authenticated_restore_binds_node_revision_and_retained_checkout() {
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
    let request = RestoreWorkspace {
        workspace: archived.id,
        expected: archived.revision,
        node: client.node().id,
    };

    check_refusals(&node, &operator, &request, &archived).await;
    older_peer::refuses_before_dispatch(&node, &request, &archived).await;
    if WORKSPACE_RESTORE_PROTOCOL.is_some() {
        assert_eq!(client.call(request.clone()).await.unwrap(), Ack);
    } else {
        assert!(matches!(
            client.call(request.clone()).await,
            Err(CallError::UnassignedProtocol {
                method: Method::RestoreWorkspace
            })
        ));
        assert_eq!(
            guarded
                .restore_ordinary_workspace(&operator, request.clone())
                .await
                .unwrap(),
            Ack,
        );
    }
    let mut expected = archived;
    expected.lifecycle = WorkspaceLifecycle::Active;
    expected.revision = expected.revision.next().unwrap();
    assert_record_and_sentinel(&guarded.0, &expected).await;
    let replay = guarded
        .restore_ordinary_workspace(&operator, request)
        .await
        .unwrap_err();
    assert_eq!(replay.code, ErrorCode::Conflict);
    assert_record_and_sentinel(&guarded.0, &expected).await;

    drop((operator, client));
    serving.await.unwrap();
    node.stop().await.unwrap();
}

async fn check_refusals(
    node: &Node,
    operator: &Connection,
    request: &RestoreWorkspace,
    archived: &WorkspaceDescriptor,
) {
    let guarded = &node.secure.service;
    let reader = operator.acting_as(Principal::Device {
        id: DeviceId::random(),
        scopes: vec![Scope::Read],
    });
    let agent = operator.acting_as(Principal::Agent {
        node: request.node,
        session: SessionId::random(),
        scopes: vec![Scope::Operate],
    });
    for caller in [&reader, &agent] {
        let error = guarded
            .restore_ordinary_workspace(caller, request.clone())
            .await
            .unwrap_err();
        assert_eq!(error.code, ErrorCode::Forbidden);
    }
    for (wrong, reason) in [
        (
            RestoreWorkspace {
                node: NodeId::random(),
                ..request.clone()
            },
            "different node",
        ),
        (
            RestoreWorkspace {
                expected: RegistryRevision::from(
                    archived
                        .revision
                        .get()
                        .checked_sub(1)
                        .expect("the fixture archive advances its revision"),
                ),
                ..request.clone()
            },
            "supplied revision",
        ),
    ] {
        let error = guarded
            .restore_ordinary_workspace(operator, wrong)
            .await
            .unwrap_err();
        assert_eq!(error.code, ErrorCode::Conflict);
        assert!(error.message.contains(reason), "{}", error.message);
        assert_record_and_sentinel(&guarded.0, archived).await;
    }
}

async fn assert_record_and_sentinel(service: &NodeService, expected: &WorkspaceDescriptor) {
    let record = service.registry_record(expected.id).await.unwrap();
    assert_eq!(record.descriptor, *expected);
    assert_eq!(
        std::fs::read_to_string(expected.path.join("sentinel.txt")).unwrap(),
        SENTINEL
    );
}

pub(super) async fn archived_workspace(
    service: &NodeService,
    source: &Path,
) -> WorkspaceDescriptor {
    let workspaces = &service.workspaces;
    let project = workspaces
        .add_project(source.to_path_buf(), None)
        .await
        .unwrap();
    let workspace = WorkspaceId::random();
    let admitted = workspaces.admit_project(project.id).await.unwrap();
    let created = workspaces
        .provision_workspace(
            workspace,
            admitted,
            WorkspaceProvision {
                project: project.id,
                isolation: WorkspaceIsolation::Worktree {
                    branch: WorktreeBranch::New {
                        name: None,
                        base: None,
                    },
                    setup: SetupChoice::Skip,
                },
                automation: WorkspaceAutomation::Allowed,
                title: None,
                visibility: WorkspaceVisibility::Foreground,
            },
            Creator::Owner,
        )
        .await
        .unwrap();
    workspaces
        .archive_workspace_retaining_checkout(workspace, created.descriptor.revision, service)
        .await
        .unwrap();
    service.registry_record(workspace).await.unwrap().descriptor
}

pub(in crate::service) fn seed_repo(git: &Path, home: &Path, root: &Path) {
    std::fs::create_dir(root).unwrap();
    std::fs::write(root.join("sentinel.txt"), SENTINEL).unwrap();
    let config = home.join("fixture.gitconfig");
    std::fs::write(
        &config,
        "[user]\nname=Fixture\nemail=fixture@example.invalid\n[core]\nautocrlf=false\n",
    )
    .unwrap();
    for args in [
        &["init", "-b", "main"][..],
        &["add", "sentinel.txt"][..],
        &["commit", "-m", "track sentinel"][..],
    ] {
        let result = Command::new(git)
            .current_dir(root)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", &config)
            .args(args)
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
    }
}

pub(super) async fn connect(node: &Node) -> (Connection, NodeClient, JoinHandle<()>) {
    let gateway = &node.secure;
    let server = Server::new(
        Arc::clone(&gateway.service),
        gateway.lifecycle.watch_info(),
        gateway.config.clone(),
        CancellationToken::new(),
    );
    let (client, node) = memory::pair(NonZeroUsize::new(16).unwrap());
    let (context, receive) = oneshot::channel();
    let serving = tokio::spawn(async move {
        server
            .serve(node, move |peer| {
                let person = Principal::Device {
                    id: DeviceId::random(),
                    scopes: vec![Scope::Operate],
                };
                let connection = Connection::owner(peer);
                context.send(connection.acting_as(person.clone())).unwrap();
                connection.acting_as(person)
            })
            .await
            .unwrap();
    });
    let client = NodeClient::over(
        client,
        ClientInfo {
            name: "restore-fixture".to_owned(),
            version: "0".to_owned(),
        },
        &ClientConfig::default(),
    )
    .await
    .unwrap();
    (receive.await.unwrap(), client, serving)
}
