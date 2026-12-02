//! Existing directory registration stays separate from compatibility opening.

use super::*;
use crate::workspace::DirectoryOpen;
use vessel_proto::ErrorCode;
use vessel_proto::registry::{
    WorkspaceBacking, WorkspaceDescriptor, WorkspaceIsolation, WorkspaceLifecycle,
};
use vessel_store::ReservationStage;

fn active(result: Result<DirectoryOpen, WorkspaceError>) -> WorkspaceDescriptor {
    match result.unwrap() {
        DirectoryOpen::Active(workspace) => workspace,
        DirectoryOpen::Retained(workspace) => panic!("expected active: {workspace:?}"),
    }
}

#[tokio::test]
async fn concurrent_compat_opens_share_the_registered_project_and_survive_restart() {
    let fixture = Fixture::new().await;
    let project = fixture.project("regular", None).await;
    let before = fixture.store.workspace_registry().await.unwrap();
    assert!(before.workspaces.is_empty());
    let (first, second) = tokio::join!(
        fixture
            .workspaces
            .open_project_workspace(project.root.clone()),
        fixture
            .workspaces
            .open_project_workspace(project.root.clone()),
    );
    let opened = active(first);
    assert_eq!(active(second), opened);
    assert_eq!(opened.project, project.id);
    assert_eq!(opened.path, project.root);
    assert_eq!(opened.backing, WorkspaceBacking::Local);
    assert_eq!(opened.lifecycle, WorkspaceLifecycle::Active);
    let registry = fixture.store.workspace_registry().await.unwrap();
    assert_eq!(registry.workspaces, std::slice::from_ref(&opened));
    assert!(registry.memberships.is_empty());
    assert_eq!(Some(registry.revision), before.revision.next());
    let owned = fixture
        .store
        .registry_reservation(opened.id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(owned.workspace, opened.id);
    assert_eq!(owned.intent.project, project.id);
    assert_eq!(owned.intent.isolation, WorkspaceIsolation::Local);
    assert_eq!(owned.stage, ReservationStage::Ready);
    assert_eq!(owned.worktree, None);

    let restored = fixture.restart().await;
    assert_eq!(
        active(restored.open_project_workspace(project.root.clone()).await),
        opened
    );
    let after = fixture.store.workspace_registry().await.unwrap();
    assert_eq!(after.revision, registry.revision, "a retry is a lookup");
    assert_eq!(
        fixture.store.registry_reservation(opened.id).await.unwrap(),
        Some(owned)
    );
    assert_eq!(restored.list_projects().await.projects, [project]);
}

#[tokio::test]
async fn compat_open_creates_exact_child_roots_and_keeps_existing_git_registration() {
    let fixture = Fixture::new().await;
    let root = fixture.repo("containing-repo", None);
    let child = root.join("child");
    std::fs::create_dir(&child).unwrap();
    let registered = fixture
        .workspaces
        .add_project(root.clone(), None)
        .await
        .unwrap();
    let parent = active(fixture.workspaces.open_project_workspace(root).await);
    let (first, retry) = tokio::join!(
        fixture.workspaces.open_project_workspace(child.clone()),
        fixture.workspaces.open_project_workspace(child.clone()),
    );
    let selected = active(first);
    assert_eq!(active(retry), selected);
    assert_eq!(parent.project, registered.id);
    assert_eq!(selected.path, child);
    assert_ne!(selected.project, parent.project);
    assert_ne!(selected.id, parent.id);
    let projects = fixture.workspaces.list_projects().await.projects;
    let child_project = projects
        .iter()
        .find(|project| project.id == selected.project)
        .unwrap();
    assert_eq!(child_project.root, selected.path);
    assert!(child_project.git);
    assert_eq!(projects.len(), 2);
}

#[tokio::test]
async fn impossible_directory_paths_add_no_project_or_workspace() {
    let fixture = Fixture::new().await;
    let file = fixture.path().join("plain-file");
    std::fs::write(&file, "fixture").unwrap();
    for path in [file, fixture.path().join("missing")] {
        let missing = fixture
            .workspaces
            .open_project_workspace(path)
            .await
            .unwrap_err();
        assert_eq!(missing.wire().code, ErrorCode::NotFound);
    }
    assert!(fixture.workspaces.list_projects().await.projects.is_empty());
    assert!(
        fixture
            .store
            .workspace_registry()
            .await
            .unwrap()
            .workspaces
            .is_empty()
    );
}

#[cfg(unix)]
#[tokio::test]
async fn directory_aliases_keep_distinct_workspaces_and_refuse_retargeting_after_restart() {
    let fixture = Fixture::new().await;
    let target = fixture.path().join("real");
    let second = fixture.path().join("another");
    let link = fixture.path().join("alias");
    std::fs::create_dir(&target).unwrap();
    std::fs::create_dir(&second).unwrap();
    std::os::unix::fs::symlink(&target, &link).unwrap();

    let plain = active(
        fixture
            .workspaces
            .open_project_workspace(target.clone())
            .await,
    );
    let alias_project = fixture
        .workspaces
        .register_open_directory(link.clone(), None)
        .await
        .unwrap();
    assert_eq!(
        alias_project.directory_identity.as_deref(),
        Some(link.as_path())
    );
    assert_eq!(alias_project.root, plain.path);
    assert_ne!(alias_project.id, plain.project);
    assert_eq!(
        fixture.store.workspace_registry().await.unwrap().workspaces,
        std::slice::from_ref(&plain)
    );
    let alias = active(
        fixture
            .workspaces
            .open_project_workspace(link.clone())
            .await,
    );
    assert_eq!(alias.project, alias_project.id);
    assert_eq!(alias.path, plain.path);
    assert_ne!(alias.id, plain.id);

    let restarted = fixture.restart().await;
    assert_eq!(
        active(restarted.open_project_workspace(link.clone()).await),
        alias
    );
    std::fs::remove_file(&link).unwrap();
    std::os::unix::fs::symlink(second, &link).unwrap();
    assert_eq!(
        restarted
            .open_project_workspace(link.clone())
            .await
            .unwrap_err()
            .wire()
            .code,
        ErrorCode::Conflict,
    );
    assert_eq!(
        restarted
            .register_open_directory(link, None)
            .await
            .unwrap_err()
            .wire()
            .code,
        ErrorCode::Conflict,
    );
    assert_eq!(
        active(restarted.open_project_workspace(target).await),
        plain
    );
    assert_eq!(
        restarted.resolve(alias.root()).await.unwrap().root.path(),
        alias.path.as_path()
    );
    assert_eq!(restarted.list_projects().await.projects.len(), 2);
}

#[tokio::test]
async fn compat_open_prefers_the_oldest_active_foreground_workspace_at_the_exact_path() {
    use vessel_proto::WorkspaceId;
    use vessel_proto::registry::{
        RegistryRevision, WorkspaceAutomation, WorkspacePin, WorkspaceVisibility,
    };
    use vessel_store::RegistryRecord;

    let fixture = Fixture::new().await;
    let project = fixture.project("multiple-placement", None).await;
    let mut descriptor = WorkspaceDescriptor {
        id: WorkspaceId::random(),
        project: project.id,
        path: project.root.clone(),
        title: None,
        automation: WorkspaceAutomation::Allowed,
        pin: WorkspacePin::Unpinned,
        backing: WorkspaceBacking::Local,
        lifecycle: WorkspaceLifecycle::Active,
        visibility: WorkspaceVisibility::Foreground,
        created_at: chrono::DateTime::UNIX_EPOCH,
        revision: RegistryRevision::ZERO,
    };
    let oldest = descriptor.clone();
    let later = descriptor
        .created_at
        .checked_add_signed(chrono::Duration::seconds(1))
        .unwrap();
    for (visibility, created_at) in [
        (WorkspaceVisibility::Foreground, later),
        (WorkspaceVisibility::Background, oldest.created_at),
    ] {
        descriptor.id = WorkspaceId::random();
        descriptor.visibility = visibility;
        descriptor.created_at = created_at;
        fixture
            .store
            .put_registry_workspace(
                RegistryRecord {
                    descriptor: descriptor.clone(),
                    recovery: None,
                },
                None,
            )
            .await
            .unwrap();
    }
    fixture
        .store
        .put_registry_workspace(
            RegistryRecord {
                descriptor: oldest.clone(),
                recovery: None,
            },
            None,
        )
        .await
        .unwrap();

    let before = fixture.store.workspace_registry().await.unwrap();
    assert_eq!(
        active(
            fixture
                .workspaces
                .open_project_workspace(project.root)
                .await
        ),
        oldest
    );
    assert_eq!(fixture.store.workspace_registry().await.unwrap(), before);
    assert!(
        fixture
            .store
            .registry_reservation(oldest.id)
            .await
            .unwrap()
            .is_none()
    );
}

#[tokio::test]
async fn exact_registration_leaves_a_git_child_without_any_workspace() {
    let fixture = Fixture::new().await;
    let root = fixture.repo("registered-directory", None);
    let child = root.join("child");
    std::fs::create_dir(&child).unwrap();
    let legacy = fixture
        .workspaces
        .add_project(child.clone(), None)
        .await
        .unwrap();
    assert_eq!(legacy.root, root);
    let (first, retry) = tokio::join!(
        fixture
            .workspaces
            .register_open_directory(child.clone(), None),
        fixture
            .workspaces
            .register_open_directory(child.clone(), None),
    );
    let first = first.unwrap();
    assert_eq!(retry.unwrap(), first);
    assert_ne!(first.id, legacy.id);
    assert_eq!(first.root, child);
    assert!(first.git);
    assert!(
        fixture
            .store
            .workspace_registry()
            .await
            .unwrap()
            .workspaces
            .is_empty()
    );
    let opened = active(fixture.workspaces.open_project_workspace(child).await);
    assert_eq!(opened.project, first.id);
}
