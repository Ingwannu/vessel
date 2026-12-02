//! The retained lifecycle keeps its real Git checkout and survives reopening the Store.

use super::*;
use vessel_store::{ReservationStage, StoreError};

const SENTINEL: &str = "kept by the workspace archive\n";

async fn current(store: &Store, id: WorkspaceId) -> vessel_proto::registry::WorkspaceDescriptor {
    store
        .registry_workspace(id)
        .await
        .unwrap()
        .unwrap()
        .descriptor
}

async fn provision(fixture: &Fixture, id: WorkspaceId) -> crate::workspace::Provisioned {
    let root = fixture.repo("retained", None);
    std::fs::write(root.join("sentinel.txt"), SENTINEL).unwrap();
    let _added = fixture.git(&root, &["add", "sentinel.txt"]);
    let _committed = fixture.git(&root, &["commit", "-m", "track the sentinel"]);
    let project = fixture.workspaces.add_project(root, None).await.unwrap();
    let intent = WorkspaceProvision {
        project: project.id,
        isolation: WorkspaceIsolation::Worktree {
            branch: WorktreeBranch::New {
                name: None,
                base: None,
            },
            setup: SetupChoice::Skip,
        },
        automation: WorkspaceAutomation::Allowed,
        title: Some("retained fixture".parse().unwrap()),
        visibility: WorkspaceVisibility::Foreground,
    };
    let admitted = fixture.workspaces.admit_project(project.id).await.unwrap();
    fixture
        .workspaces
        .provision_workspace(id, admitted, intent, Creator::Owner)
        .await
        .unwrap()
}

async fn verify_refusals(
    fixture: &Fixture,
    workspace: &crate::workspace::Provisioned,
    worktree: vessel_proto::WorktreeId,
    actors: &Actors,
) {
    let id = workspace.descriptor.id;
    let workspaces = &fixture.workspaces;
    let starting = workspaces.start_in(worktree).unwrap();
    let before = current(&fixture.store, id).await;
    assert!(matches!(
        workspaces
            .archive_workspace_retaining_checkout(id, before.revision, actors)
            .await,
        Err(WorkspaceError::Busy(_))
    ));
    assert_eq!(current(&fixture.store, id).await, before);
    drop(starting);

    let lease = workspaces
        .admit_workspace_start(workspace, actors.foreign)
        .await
        .unwrap();
    let pending = current(&fixture.store, id).await;
    assert!(matches!(
        workspaces
            .archive_workspace_retaining_checkout(id, pending.revision, actors)
            .await,
        Err(WorkspaceError::Store(StoreError::RegistryConflict))
    ));
    assert_eq!(current(&fixture.store, id).await, pending);
    fixture
        .store
        .complete_registry_start(lease.clone())
        .await
        .unwrap();
    let unjoined = current(&fixture.store, id).await;
    assert!(matches!(
        workspaces
            .archive_workspace_retaining_checkout(id, unjoined.revision, actors)
            .await,
        Err(WorkspaceError::Store(StoreError::RegistryConflict))
    ));
    fixture.store.registry_member_joined(lease).await.unwrap();

    actors.foreign_live.store(true, Ordering::SeqCst);
    assert!(matches!(
        workspaces
            .archive_workspace_retaining_checkout(id, unjoined.revision, actors)
            .await,
        Err(WorkspaceError::Busy(_))
    ));
    assert_eq!(current(&fixture.store, id).await, unjoined);
    actors.foreign_live.store(false, Ordering::SeqCst);
}

async fn verify_missing_checkout(
    fixture: &Fixture,
    workspaces: &Arc<Workspaces>,
    store: &Store,
    archived: &vessel_proto::registry::WorkspaceDescriptor,
    actors: &Actors,
) {
    let moved = fixture.path().join("temporarily-missing-checkout");
    std::fs::rename(&archived.path, &moved).unwrap();
    assert!(matches!(
        workspaces
            .restore_retained_workspace(archived.id, archived.revision, actors)
            .await,
        Err(WorkspaceError::Conflict(_))
    ));
    assert_eq!(&current(store, archived.id).await, archived);
    std::fs::rename(&moved, &archived.path).unwrap();
}

#[tokio::test]
async fn retained_archive_and_restore_reuse_the_exact_tracked_checkout() {
    let fixture = Fixture::new().await;
    let id = WorkspaceId::random();
    let workspace = provision(&fixture, id).await;
    let WorkspaceBacking::Managed { worktree } = workspace.descriptor.backing else {
        panic!("fixture needs a managed checkout");
    };
    let path = &workspace.descriptor.path;
    assert_eq!(
        fixture.git(path, &["ls-files", "--error-unmatch", "sentinel.txt"]),
        "sentinel.txt"
    );
    let actors = Actors {
        scheduled: SessionId::random(),
        foreign: WorkspaceResource::Terminal {
            terminal: TerminalId::random(),
        },
        foreign_live: AtomicBool::new(false),
        stopped: AtomicUsize::new(0),
    };
    verify_refusals(&fixture, &workspace, worktree, &actors).await;
    let before = current(&fixture.store, id).await;
    let members = fixture.store.registry_members(id).await.unwrap();
    fixture
        .workspaces
        .archive_workspace_retaining_checkout(id, before.revision, &actors)
        .await
        .unwrap();
    let archived = current(&fixture.store, id).await;
    assert!(matches!(
        archived.lifecycle,
        WorkspaceLifecycle::Archived { .. }
    ));
    assert_eq!(archived.revision, before.revision.next().unwrap());
    assert_eq!(
        std::fs::read_to_string(path.join("sentinel.txt")).unwrap(),
        SENTINEL
    );

    fixture.stop.cancel();
    assert!(fixture.tasks.close());
    fixture.tasks.wait().await;
    fixture.store.close().await;
    let store = Store::open(&fixture.data, StoreConfig::default())
        .await
        .unwrap()
        .store;
    let stop = CancellationToken::new();
    let tasks = TaskTracker::new();
    let workspaces = start(
        &fixture.temp,
        &fixture.data,
        &fixture.env,
        &store,
        &tasks,
        &stop,
    )
    .await;
    workspaces.retire_reconciled_archives().await;
    assert_eq!(
        store.registry_reservation(id).await.unwrap().unwrap().stage,
        ReservationStage::Ready
    );
    assert_eq!(current(&store, id).await, archived);

    workspaces
        .archive_workspace_retaining_checkout(id, before.revision, &actors)
        .await
        .unwrap();
    assert_eq!(current(&store, id).await, archived);
    verify_missing_checkout(&fixture, &workspaces, &store, &archived, &actors).await;
    workspaces
        .restore_retained_workspace(id, archived.revision, &actors)
        .await
        .unwrap();
    workspaces
        .restore_retained_workspace(id, archived.revision, &actors)
        .await
        .unwrap();
    let restored = current(&store, id).await;
    assert_eq!(
        restored,
        vessel_proto::registry::WorkspaceDescriptor {
            revision: archived.revision.next().unwrap(),
            ..before.clone()
        }
    );
    assert!(matches!(
        workspaces
            .archive_workspace_retaining_checkout(id, before.revision, &actors)
            .await,
        Err(WorkspaceError::Store(StoreError::RegistryConflict))
    ));
    assert_eq!(store.registry_members(id).await.unwrap(), members);
    assert_eq!(actors.stopped.load(Ordering::SeqCst), 0);
    assert_eq!(
        std::fs::read_to_string(path.join("sentinel.txt")).unwrap(),
        SENTINEL
    );
    stop.cancel();
    assert!(tasks.close());
    tasks.wait().await;
    store.close().await;
}
