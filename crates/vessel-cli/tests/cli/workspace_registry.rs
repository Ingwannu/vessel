//! Workspace inspection uses the live registry and exact IDs across same-name nodes.

use std::path::Path;

use chrono::Utc;
use vessel_node::DataDir;
use vessel_proto::registry::{
    RegistryRevision, WorkspaceAutomation, WorkspaceBacking, WorkspaceDescriptor,
    WorkspaceLifecycle, WorkspacePin, WorkspaceVisibility,
};
use vessel_proto::workspace::AddProject;
use vessel_proto::{ProjectId, WorkspaceId};
use vessel_store::{RegistryRecord, Store, StoreConfig};

use super::{Fixture, within};

mod open;
mod restore;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn lists_and_inspects_the_selected_nodes_registered_workspaces() {
    within(async {
        let root = tempfile::tempdir().unwrap();
        let foreground = WorkspaceId::random();
        let background = WorkspaceId::random();
        let archived = WorkspaceId::random();
        let fixture = registered_node(
            root.path(),
            [foreground, background, archived, WorkspaceId::random()],
        )
        .await;
        let node = fixture.owner().await.node().id;

        let listed = fixture.vessel(&["workspace", "list"], b"").await;
        assert!(listed.ok, "{}", listed.stderr);
        assert!(listed.stdout.starts_with(&format!("Node {node}\n")));
        assert!(listed.stdout.contains(&foreground.to_string()));
        assert!(!listed.stdout.contains(&background.to_string()));
        assert!(!listed.stdout.contains(&archived.to_string()));

        let all = fixture
            .vessel(&["workspace", "ls", "--background"], b"")
            .await;
        assert!(all.ok, "{}", all.stderr);
        assert!(all.stdout.contains(&foreground.to_string()));
        assert!(all.stdout.contains(&background.to_string()));
        assert!(!all.stdout.contains(&archived.to_string()));

        let id = archived.to_string();
        let shown = fixture.vessel(&["workspace", "show", &id], b"").await;
        assert!(shown.ok, "{}", shown.stderr);
        assert!(shown.stdout.contains(&id));
        assert!(shown.stdout.contains("archived, foreground"));
        assert!(shown.stdout.contains("Archived fixture"));
        assert!(shown.stdout.contains("Revision    0"));

        let other = Fixture::start().await;
        let actual = fixture.owner().await;
        let different = other.owner().await;
        assert_eq!(actual.node().name, different.node().name);
        assert_ne!(actual.node().id, different.node().id);
        drop((actual, different));
        let missing = other.vessel(&["workspace", "show", &id], b"").await;
        assert!(!missing.ok);
        assert!(missing.stdout.is_empty());
        assert!(
            missing
                .stderr
                .contains("workspace is not registered on this node")
        );
        other.stop().await;
        fixture.stop().await;
    })
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn lists_archived_workspaces_on_the_selected_node() {
    within(async {
        let root = tempfile::tempdir().unwrap();
        let [active, active_background, archived, archived_background] =
            std::array::from_fn(|_| WorkspaceId::random());
        let fixture = registered_node(
            root.path(),
            [active, active_background, archived, archived_background],
        )
        .await;
        let node = fixture.owner().await.node().id;
        let listed = fixture
            .vessel(&["workspace", "list", "--archived"], b"")
            .await;
        assert!(listed.ok, "{}", listed.stderr);
        assert!(listed.stdout.starts_with(&format!("Node {node}\n")));
        assert!(listed.stdout.contains(&archived.to_string()));
        assert!(listed.stdout.contains("archived, foreground"));
        for excluded in [active, active_background, archived_background] {
            assert!(!listed.stdout.contains(&excluded.to_string()));
        }

        let all = fixture
            .vessel(&["workspace", "ls", "--archived", "--background"], b"")
            .await;
        assert!(all.ok, "{}", all.stderr);
        assert!(all.stdout.contains(&archived.to_string()));
        assert!(all.stdout.contains(&archived_background.to_string()));
        assert!(all.stdout.contains("archived, background"));
        assert!(!all.stdout.contains(&active.to_string()));
        assert!(!all.stdout.contains(&active_background.to_string()));
        fixture.stop().await;

        let other = Fixture::start().await;
        let other_node = other.owner().await.node().id;
        assert_ne!(node, other_node);
        let empty = other
            .vessel(&["workspace", "list", "--archived"], b"")
            .await;
        assert!(empty.ok, "{}", empty.stderr);
        assert_eq!(
            empty.stdout,
            format!("Node {other_node}\nNo matching archived workspaces\n"),
        );
        other.stop().await;
    })
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn renames_and_resets_an_exact_active_workspace() {
    within(async {
        let root = tempfile::tempdir().unwrap();
        let foreground = WorkspaceId::random();
        let background = WorkspaceId::random();
        let archived = WorkspaceId::random();
        let fixture = registered_node(
            root.path(),
            [foreground, background, archived, WorkspaceId::random()],
        )
        .await;
        let id = foreground.to_string();

        let no_title = fixture.vessel(&["workspace", "rename", &id], b"").await;
        assert!(!no_title.ok);
        assert!(no_title.stderr.contains("required"), "{}", no_title.stderr);
        let both = fixture
            .vessel(&["workspace", "rename", &id, "Other title", "--reset"], b"")
            .await;
        assert!(!both.ok);
        assert!(
            both.stderr.contains("cannot be used with"),
            "{}",
            both.stderr
        );

        let rename = fixture
            .vessel(&["workspace", "rename", &id, " New fixture title "], b"")
            .await;
        assert!(rename.ok, "{}", rename.stderr);
        assert!(rename.stdout.contains("New fixture title"));
        let read = fixture.vessel(&["workspace", "show", &id], b"").await;
        assert!(read.ok, "{}", read.stderr);
        assert!(read.stdout.contains("New fixture title"));

        let reset = fixture
            .vessel(&["workspace", "rename", &id, "--reset"], b"")
            .await;
        assert!(reset.ok, "{}", reset.stderr);
        assert!(reset.stdout.contains("(no override)"));
        let read = fixture.vessel(&["workspace", "show", &id], b"").await;
        assert!(read.ok, "{}", read.stderr);
        assert!(read.stdout.contains("(no override)"));
        let sibling = fixture
            .vessel(&["workspace", "show", &background.to_string()], b"")
            .await;
        assert!(sibling.ok, "{}", sibling.stderr);
        assert!(sibling.stdout.contains("Background fixture"));

        let refused = fixture
            .vessel(
                &[
                    "workspace",
                    "rename",
                    &archived.to_string(),
                    "Archived change",
                ],
                b"",
            )
            .await;
        assert!(!refused.ok);
        assert!(refused.stdout.is_empty());
        assert!(refused.stderr.contains("workspace is not active"));
        fixture.stop().await;
    })
    .await;
}

async fn registered_node(path: &Path, ids: [WorkspaceId; 4]) -> Fixture {
    let fixture = Fixture::start().await;
    let project = fixture
        .owner()
        .await
        .call(AddProject {
            path: path.to_owned(),
            name: Some("workspace-cli-fixture".parse().unwrap()),
            exact_node: None,
        })
        .await
        .unwrap();
    fixture
        .restart_after(|dir| seed(dir, project.id, path, ids))
        .await
}

async fn seed(dir: DataDir, project: ProjectId, path: &Path, ids: [WorkspaceId; 4]) {
    let [foreground, background, archived, archived_background] = ids;
    let store = Store::open(&dir, StoreConfig::default())
        .await
        .unwrap()
        .store;
    let at = Utc::now();
    let rows = [
        (
            foreground,
            WorkspaceVisibility::Foreground,
            WorkspaceLifecycle::Active,
            "Foreground fixture",
        ),
        (
            background,
            WorkspaceVisibility::Background,
            WorkspaceLifecycle::Active,
            "Background fixture",
        ),
        (
            archived,
            WorkspaceVisibility::Foreground,
            WorkspaceLifecycle::Archived { at },
            "Archived fixture",
        ),
        (
            archived_background,
            WorkspaceVisibility::Background,
            WorkspaceLifecycle::Archived { at },
            "Archived background fixture",
        ),
    ];
    for (id, visibility, lifecycle, title) in rows {
        store
            .put_registry_workspace(
                RegistryRecord {
                    descriptor: WorkspaceDescriptor {
                        id,
                        project,
                        path: path.to_owned(),
                        title: Some(title.parse().unwrap()),
                        automation: WorkspaceAutomation::Allowed,
                        pin: WorkspacePin::Unpinned,
                        backing: WorkspaceBacking::Local,
                        lifecycle,
                        visibility,
                        created_at: at,
                        revision: RegistryRevision::ZERO,
                    },
                    recovery: None,
                },
                None,
            )
            .await
            .unwrap();
    }
    store.close().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn restore_requires_an_inspected_node_and_revision() {
    within(async {
        let fixture = Fixture::start().await;
        let id = WorkspaceId::random().to_string();
        let wrong_node = vessel_proto::NodeId::random().to_string();
        let missing = fixture.vessel(&["workspace", "restore", &id], b"").await;
        assert!(!missing.ok);
        assert!(missing.stderr.contains("--expected-node"));
        assert!(missing.stderr.contains("--at-revision"));

        let refused = fixture
            .vessel(
                &[
                    "workspace",
                    "restore",
                    &id,
                    "--expected-node",
                    &wrong_node,
                    "--at-revision",
                    "0",
                ],
                b"",
            )
            .await;
        assert!(!refused.ok);
        assert!(refused.stdout.is_empty());
        let message = if vessel_proto::registry::WORKSPACE_RESTORE_PROTOCOL.is_some() {
            "restore target is on a different node"
        } else {
            "protocol version is not assigned"
        };
        assert!(refused.stderr.contains(message), "{}", refused.stderr);
        fixture.stop().await;
    })
    .await;
}
