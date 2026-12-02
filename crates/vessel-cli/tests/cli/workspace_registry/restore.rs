//! Exercise the actual CLI against a retained, real Git checkout on a disposable node.

use std::{path::Path, process::Command};

use chrono::Utc;
use vessel_harness::Lookup;
use vessel_node::DataDir;
use vessel_proto::WorkspaceId;
use vessel_proto::registry::{
    RegistryRevision, WORKSPACE_RESTORE_PROTOCOL, WorkspaceAutomation, WorkspaceBacking,
    WorkspaceDescriptor, WorkspaceIsolation, WorkspaceLifecycle, WorkspacePin, WorkspaceVisibility,
};
use vessel_proto::workspace::{
    AddProject, CreateWorktree, CreateWorktreeOutcome, SetupChoice, WorktreeBranch, WorktreeInfo,
};
use vessel_store::{
    RegistryRecord, RegistryReservation, ReservationStage, Store, StoreConfig, WorkspaceProvision,
};

use super::{Fixture, within};

const FILE: &str = "sentinel.txt";
const RETAINED: &str = "local edit retained across workspace restore\n";

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn inspect_restore_and_reinspect_the_same_managed_checkout() {
    within(async {
        let id = WorkspaceId::random();
        let root = tempfile::tempdir().unwrap();
        let (fixture, checkout) = managed_archive(root.path(), id).await;
        let node_id = fixture.owner().await.node().id.to_string();
        let workspace_id = id.to_string();

        let before = fixture
            .vessel(&["workspace", "show", &workspace_id], b"")
            .await;
        assert!(before.ok, "{}", before.stderr);
        assert_identity(&before.stdout, id, &checkout);
        assert_eq!(field(&before.stdout, "State"), "archived, foreground");
        let inspected_node = field(&before.stdout, "Node");
        assert_eq!(inspected_node, node_id);
        let revision = field(&before.stdout, "Revision");
        assert_eq!(revision, "1");
        let next = revision.parse::<u64>().unwrap().checked_add(1).unwrap();
        assert_eq!(
            std::fs::read_to_string(checkout.path.join(FILE)).unwrap(),
            RETAINED
        );

        let restored = fixture
            .vessel(
                &[
                    "workspace",
                    "restore",
                    &workspace_id,
                    "--expected-node",
                    inspected_node,
                    "--at-revision",
                    revision,
                ],
                b"",
            )
            .await;
        let after = fixture
            .vessel(&["workspace", "show", &workspace_id], b"")
            .await;
        assert!(after.ok, "{}", after.stderr);
        assert_identity(&after.stdout, id, &checkout);
        assert_eq!(field(&after.stdout, "Node"), inspected_node);
        if WORKSPACE_RESTORE_PROTOCOL.is_some() {
            assert!(restored.ok, "{}", restored.stderr);
            assert_eq!(
                restored.stdout,
                format!("Node {inspected_node}\nRestored workspace {workspace_id}\n")
            );
            assert_eq!(field(&after.stdout, "State"), "active, foreground");
            assert_eq!(field(&after.stdout, "Revision"), next.to_string());
        } else {
            assert!(!restored.ok);
            assert!(restored.stdout.is_empty());
            assert!(
                restored.stderr.contains("protocol version is not assigned"),
                "{}",
                restored.stderr
            );
            assert_eq!(before.stdout, after.stdout);
        }
        assert_eq!(
            std::fs::read_to_string(checkout.path.join(FILE)).unwrap(),
            RETAINED
        );
        fixture.stop().await;
    })
    .await;
}

fn field<'a>(text: &'a str, name: &str) -> &'a str {
    let prefix = format!("{name} ");
    text.lines()
        .find_map(|line| line.trim_start().strip_prefix(&prefix).map(str::trim))
        .unwrap_or_else(|| panic!("missing {name} in {text}"))
}

fn assert_identity(text: &str, id: WorkspaceId, checkout: &WorktreeInfo) {
    assert_eq!(field(text, "Workspace"), id.to_string());
    assert_eq!(field(text, "Project"), checkout.project.to_string());
    assert_eq!(field(text, "Path"), checkout.path.display().to_string());
    assert_eq!(field(text, "Backing"), format!("worktree {}", checkout.id));
}

async fn managed_archive(root: &Path, id: WorkspaceId) -> (Fixture, WorktreeInfo) {
    let git = which::which("git").unwrap();
    let repo = root.join("git-project");
    seed_repo(&git, &repo);
    let fixture = Fixture::start_with(|config, _| {
        config.harness_lookup = Lookup::new(
            config
                .harness_lookup
                .dirs()
                .iter()
                .cloned()
                .chain([git.parent().unwrap().to_path_buf()]),
        );
    })
    .await;
    let owner = fixture.owner().await;
    let project = owner
        .call(AddProject {
            path: repo,
            name: None,
            exact_node: None,
        })
        .await
        .unwrap();
    let branch = WorktreeBranch::New {
        name: None,
        base: None,
    };
    let created = owner
        .call(CreateWorktree {
            project: project.id,
            branch: branch.clone(),
            setup: SetupChoice::Skip,
        })
        .await
        .unwrap();
    let CreateWorktreeOutcome::Created { worktree: checkout } = created else {
        panic!("expected a managed checkout, got {created:?}");
    };
    assert_eq!(
        std::fs::read_to_string(checkout.path.join(FILE)).unwrap(),
        "tracked fixture\n"
    );
    std::fs::write(checkout.path.join(FILE), RETAINED).unwrap();
    drop(owner);

    // No ordinary retained-archive RPC is required to prepare the fixture.
    // Keep the real node-created worktree and publish its exact reservation
    // through the Store's lifecycle while the fixture node is stopped.
    let fixture = fixture
        .restart_after(|data| seed_archive(data, id, checkout.clone(), branch))
        .await;
    (fixture, checkout)
}

async fn seed_archive(
    data: DataDir,
    id: WorkspaceId,
    checkout: WorktreeInfo,
    branch: WorktreeBranch,
) {
    let store = Store::open(&data, StoreConfig::default())
        .await
        .unwrap()
        .store;
    let descriptor = WorkspaceDescriptor {
        id,
        project: checkout.project,
        path: checkout.path.clone(),
        title: None,
        automation: WorkspaceAutomation::Allowed,
        pin: WorkspacePin::Unpinned,
        backing: WorkspaceBacking::Managed {
            worktree: checkout.id,
        },
        lifecycle: WorkspaceLifecycle::Active,
        visibility: WorkspaceVisibility::Foreground,
        created_at: checkout.created_at,
        revision: RegistryRevision::ZERO,
    };
    store
        .reserve_registry_workspace(RegistryReservation {
            workspace: id,
            intent: WorkspaceProvision {
                project: descriptor.project,
                isolation: WorkspaceIsolation::Worktree {
                    branch,
                    setup: SetupChoice::Skip,
                },
                automation: descriptor.automation.clone(),
                title: None,
                visibility: descriptor.visibility,
            },
            worktree: Some(checkout.id),
            stage: ReservationStage::Reserved,
        })
        .await
        .unwrap();
    store
        .set_registry_reservation_stage(id, ReservationStage::Reserved, ReservationStage::Creating)
        .await
        .unwrap();
    store
        .complete_registry_workspace(RegistryRecord {
            descriptor,
            recovery: Some(checkout),
        })
        .await
        .unwrap();
    store
        .archive_retained_workspace(id, RegistryRevision::ZERO, Utc::now())
        .await
        .unwrap();
    store.close().await;
}

fn seed_repo(git: &Path, repo: &Path) {
    std::fs::create_dir(repo).unwrap();
    std::fs::write(repo.join(FILE), "tracked fixture\n").unwrap();
    let config = repo.with_extension("gitconfig");
    std::fs::write(&config, "[user]\nname=Fixture\nemail=fixture@example.invalid\n[core]\nautocrlf=false\n[commit]\ngpgsign=false\n").unwrap();
    for args in [
        &["init", "-b", "main"][..],
        &["config", "--local", "core.autocrlf", "false"][..],
        &["add", FILE][..],
        &["commit", "-m", "track sentinel"][..],
    ] {
        let result = Command::new(git)
            .current_dir(repo)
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
