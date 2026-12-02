//! Disposable Git and Store regression for managed checkout identity at recovery.
use super::*;
use crate::workspace::ReconciledProvision;
use vessel_proto::WorkspaceId;
use vessel_proto::registry::{
    WorkspaceAutomation, WorkspaceBacking, WorkspaceIsolation, WorkspaceVisibility,
};
use vessel_store::{RegistryReservation, ReservationStage, WorkspaceProvision};

async fn interrupted_managed_provision() -> (Fixture, WorktreeInfo, RegistryReservation) {
    let fixture = Fixture::new().await;
    let project = fixture.project("retained-provision", None).await;
    let CreateWorktreeOutcome::Created { worktree } = fixture
        .create(project.id, Creator::Owner, SetupChoice::Skip)
        .await
    else {
        panic!("fixture checkout could not be created without setup");
    };
    let reservation = RegistryReservation {
        workspace: WorkspaceId::random(),
        worktree: Some(worktree.id),
        stage: ReservationStage::Uncertain,
        intent: WorkspaceProvision {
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
    };
    fixture
        .store
        .reserve_registry_workspace(reservation.clone())
        .await
        .unwrap();
    (fixture, worktree, reservation)
}

#[tokio::test]
async fn interrupted_managed_provision_checks_the_exact_retained_checkout() {
    let (fixture, worktree, reservation) = interrupted_managed_provision().await;
    let id = reservation.workspace;
    let dot_git = worktree.path.join(".git");
    let original = std::fs::read(&dot_git).unwrap();
    std::fs::write(&dot_git, "unrelated checkout marker\n").unwrap();
    let recovery = fixture.workspaces.reconcile_workspace_provision(id).await;
    assert!(matches!(recovery, Err(WorkspaceError::Conflict(_))));
    assert!(
        fixture
            .store
            .registry_workspace(id)
            .await
            .unwrap()
            .is_none()
    );
    assert_eq!(
        fixture.store.registry_reservation(id).await.unwrap(),
        Some(reservation)
    );
    assert_eq!(
        std::fs::read_to_string(worktree.path.join("README.md")).unwrap(),
        "hello\n"
    );

    std::fs::write(dot_git, original).unwrap();
    let recovered = fixture
        .workspaces
        .reconcile_workspace_provision(id)
        .await
        .unwrap();
    let ReconciledProvision::Published(descriptor) = recovered else {
        panic!("confirmed backing must publish the existing reservation");
    };
    assert_eq!(descriptor.id, id);
    assert_eq!(descriptor.path, worktree.path);
    assert_eq!(
        descriptor.backing,
        WorkspaceBacking::Managed {
            worktree: worktree.id
        }
    );
    assert_eq!(
        fixture
            .store
            .registry_reservation(id)
            .await
            .unwrap()
            .unwrap()
            .stage,
        ReservationStage::Ready
    );
    let replay = fixture
        .workspaces
        .reconcile_workspace_provision(id)
        .await
        .unwrap();
    assert!(matches!(replay, ReconciledProvision::Published(same) if same == descriptor));
    fixture.stop.cancel();
}
