//! Compatibility open operates on the selected node and returns the stored identity.

use vessel_proto::registry::{ListWorkspaces, OPEN_PROJECT_WORKSPACE_PROTOCOL};

use super::*;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn workspace_open_returns_the_same_identity_and_refuses_the_same_path_on_another_node() {
    within(async {
        let directory = tempfile::tempdir().unwrap();
        let path = std::fs::canonicalize(directory.path()).unwrap();
        let text = path.to_str().unwrap();
        let first = Fixture::start().await;
        let client = first.owner().await;
        let expected = client.node().id.to_string();
        let arguments = ["workspace", "open", text, "--expected-node", &expected];
        let opened = first.vessel(&arguments, b"").await;
        if OPEN_PROJECT_WORKSPACE_PROTOCOL.is_none() {
            assert!(!opened.ok);
            assert!(opened.stdout.is_empty());
            assert!(
                opened.stderr.contains("workspace.open_project"),
                "{}",
                opened.stderr
            );
            assert!(
                client
                    .call(ListWorkspaces::default())
                    .await
                    .unwrap()
                    .is_empty()
            );
            drop(client);
            first.stop().await;
            return;
        }
        assert!(opened.ok, "{}", opened.stderr);
        let retried = first.vessel(&arguments, b"").await;
        assert!(retried.ok, "{}", retried.stderr);
        assert_eq!(retried.stdout, opened.stdout);
        let list = client.call(ListWorkspaces::default()).await.unwrap();
        let [only] = list.as_slice() else {
            panic!("one workspace, found {list:?}")
        };
        assert!(opened.stdout.contains(&only.workspace.id.to_string()));
        assert_eq!(only.workspace.path, path);
        assert!(opened.stdout.contains("Revision    0"));

        let second = Fixture::start().await;
        let other = second.owner().await;
        assert_eq!(client.node().name, other.node().name);
        assert_ne!(client.node().id, other.node().id);
        let refused = second.vessel(&arguments, b"").await;
        assert!(!refused.ok);
        assert!(refused.stdout.is_empty());
        assert!(refused.stderr.contains("different node"));
        assert!(
            other
                .call(ListWorkspaces::default())
                .await
                .unwrap()
                .is_empty()
        );
        drop((client, other));
        first.stop().await;
        second.stop().await;
    })
    .await;
}
