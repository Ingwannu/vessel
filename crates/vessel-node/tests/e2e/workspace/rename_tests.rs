//! The Files client's authenticated rename, over the existing request.

use std::fs;
use std::path::Path;
use std::process::Command;

use vessel_proto::ErrorCode;
use vessel_proto::workspace::{RenamePath, WorkspaceRoot};

use super::{Fixture, code, lookup, new_worktree, within};

fn git(path: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .args(args)
        .current_dir(path)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).trim().to_owned()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn files_rename_stages_only_the_selected_worktree_and_retries_after_git_failure() {
    within(async {
        let fixture = Fixture::new();
        let node = fixture
            .start_with(|config| config.harness_lookup = lookup(&fixture))
            .await;
        let owner = fixture.connect(&node).await;
        let (_folder, project) = crate::tidying::project(&owner).await;
        let worktree = new_worktree(&owner, project.id).await;
        let path = &worktree.path;
        let rename = RenamePath {
            root: WorkspaceRoot::Worktree {
                worktree: worktree.id,
            },
            from: "README.md".parse().unwrap(),
            to: "guide.txt".parse().unwrap(),
        };
        let lock = path.join(git(path, &["rev-parse", "--git-path", "index.lock"]));
        fs::write(&lock, "another Git operation").unwrap();
        assert_eq!(
            code(owner.call(rename.clone()).await),
            ErrorCode::Unavailable
        );
        assert_eq!(
            fs::read_to_string(path.join("README.md")).unwrap(),
            "hello\n"
        );
        assert!(!path.join("guide.txt").exists());
        assert_eq!(git(path, &["diff", "--cached", "--name-status"]), "");

        fs::remove_file(lock).unwrap();
        let _renamed = owner.call(rename.clone()).await.unwrap();
        assert_eq!(
            git(path, &["diff", "--cached", "--name-status", "-M"]),
            "R100\tREADME.md\tguide.txt"
        );
        assert!(!path.join("README.md").exists());
        assert_eq!(
            fs::read_to_string(path.join("guide.txt")).unwrap(),
            "hello\n"
        );
        assert_eq!(git(&project.root, &["status", "--short"]), "");
        assert!(project.root.join("README.md").is_file());
        assert!(!project.root.join("guide.txt").exists());
        assert_eq!(code(owner.call(rename).await), ErrorCode::NotFound);
    })
    .await;
}
