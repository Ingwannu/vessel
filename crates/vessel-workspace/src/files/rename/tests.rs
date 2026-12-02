use super::*;
use crate::testing::Sandbox;

fn rel(text: &str) -> RelPath {
    text.parse().unwrap()
}

async fn move_path(git: &Git, root: &Root, from: &str, to: &str) -> Result<(), FileError> {
    rename(RenameGit::Registered(git), root, &rel(from), &rel(to)).await
}

#[tokio::test]
async fn tracked_files_and_folders_move_in_the_index_and_untracked_names_stay_literal() {
    let sandbox = Sandbox::new();
    let dir = sandbox.repo("files");
    Sandbox::write(&dir, "i.tsx", "tracked sibling\n");
    Sandbox::write(&dir, "folder/child.txt", "directory entry\n");
    Sandbox::write(&dir, "Tracked.txt", "first spelling\n");
    Sandbox::write(&dir, "[route].tsx", "original\n");
    sandbox.run(&dir, &["add", "-A"]);
    sandbox.run(&dir, &["commit", "-qm", "files"]);
    Sandbox::write(&dir, "[id].tsx", "untracked bracketed name\n");
    Sandbox::write(&dir, "folder/loose.txt", "untracked child\n");
    Sandbox::write(&dir, "[route].tsx", "original\nstaged\n");
    sandbox.run(&dir, &["--literal-pathspecs", "add", "--", "[route].tsx"]);
    Sandbox::write(&dir, "[route].tsx", "original\nstaged\nunstaged\n");

    let root = Root::open(&dir).unwrap();
    let git = sandbox.git().await;
    move_path(&git, &root, "[id].tsx", "loose.tsx")
        .await
        .unwrap();
    move_path(&git, &root, "[route].tsx", "renamed.tsx")
        .await
        .unwrap();
    move_path(&git, &root, "folder", "moved-folder")
        .await
        .unwrap();
    move_path(&git, &root, "Tracked.txt", "tracked.txt")
        .await
        .unwrap();
    assert_eq!(
        sandbox.output(&dir, &["show", ":renamed.tsx"]),
        "original\nstaged"
    );
    assert_eq!(
        fs::read_to_string(dir.join("renamed.tsx")).unwrap(),
        "original\nstaged\nunstaged\n"
    );
    assert_eq!(
        sandbox.output(&dir, &["ls-files"]),
        "README.md\ni.tsx\nmoved-folder/child.txt\nrenamed.tsx\ntracked.txt",
    );
    assert_eq!(
        fs::read_to_string(dir.join("loose.tsx")).unwrap(),
        "untracked bracketed name\n"
    );
    assert_eq!(
        fs::read_to_string(dir.join("moved-folder/loose.txt")).unwrap(),
        "untracked child\n"
    );
}

#[tokio::test]
async fn an_inherited_git_index_and_worktree_cannot_steal_a_files_rename() {
    let sandbox = Sandbox::new();
    let dir = sandbox.repo("selected");
    let other = sandbox.repo("other");
    let setup = crate::git::GitSetup {
        program: which::which("git").unwrap(),
        no_hooks: sandbox.path().join("no-hooks"),
        env: vec![
            (
                "GIT_CONFIG_GLOBAL".to_owned(),
                sandbox.path().join("gitconfig").into_os_string(),
            ),
            ("GIT_CONFIG_NOSYSTEM".to_owned(), "1".into()),
            ("GIT_DIR".to_owned(), other.join(".git").into_os_string()),
            ("GIT_WORK_TREE".to_owned(), other.clone().into_os_string()),
            (
                "GIT_INDEX_FILE".to_owned(),
                other.join(".git/index").into_os_string(),
            ),
            ("GIT_LITERAL_PATHSPECS".to_owned(), "0".into()),
        ],
    };
    let git = Git::probe(Some(setup)).await.git.unwrap();
    let root = Root::open(&dir).unwrap();
    rename(
        RenameGit::Detect(&git),
        &root,
        &rel("README.md"),
        &rel("new.txt"),
    )
    .await
    .unwrap();
    assert_eq!(
        sandbox.output(&dir, &["diff", "--cached", "--name-status", "-M"]),
        "R100\tREADME.md\tnew.txt"
    );
    assert_eq!(sandbox.output(&other, &["status", "--short"]), "");
    assert!(other.join("README.md").is_file());
}

#[tokio::test]
async fn refused_tracked_renames_leave_both_working_entries_and_the_index_unchanged() {
    let sandbox = Sandbox::new();
    let dir = sandbox.repo("files");
    Sandbox::write(&dir, "other.txt", "keep this\n");
    sandbox.run(&dir, &["add", "other.txt"]);
    let root = Root::open(&dir).unwrap();
    let git = sandbox.git().await;
    let index = fs::read(dir.join(".git/index")).unwrap();

    assert!(matches!(
        move_path(&git, &root, "README.md", "other.txt").await,
        Err(FileError::Exists(_))
    ));
    fs::remove_file(dir.join("other.txt")).unwrap();
    assert!(
        matches!(
            move_path(&git, &root, "README.md", "other.txt").await,
            Err(FileError::Exists(_))
        ),
        "a destination can exist only in the index"
    );
    fs::write(dir.join(".git/index.lock"), b"held by another git").unwrap();
    assert!(matches!(
        move_path(&git, &root, "README.md", "new.txt").await,
        Err(FileError::Git(GitError::Failed { .. }))
    ));
    assert_eq!(
        fs::read_to_string(dir.join("README.md")).unwrap(),
        "hello\n"
    );
    assert!(!dir.join("new.txt").exists());
    assert_eq!(fs::read(dir.join(".git/index")).unwrap(), index);
    assert!(matches!(
        move_path(&git, &root, "missing.txt", "new.txt").await,
        Err(FileError::Path(PathError::NotFound(_)))
    ));
}
