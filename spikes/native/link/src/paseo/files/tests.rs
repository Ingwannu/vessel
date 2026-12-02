//! The daemon's wire contract and no-retarget rules without a daemon process.

use super::*;

#[test]
fn exact_root_and_relative_paths_are_kept() {
    let unix = WorkspaceDirectory::new("/home/operator/worktree".to_owned()).unwrap();
    assert!(WorkspaceDirectory::new("relative/directory".to_owned()).is_err());
    assert!(WorkspaceDirectory::new(" /relative-to-another-root".to_owned()).is_err());
    let windows = WorkspaceDirectory::new(r"C:\Users\Operator\worktree".to_owned()).unwrap();
    assert!(windows.addressable(&"nested/file.txt".parse().unwrap()));
    assert_eq!(wire::path(&RelPath::root()), ".");
    for unsafe_name in ["file ", " file", "~/file", "~"] {
        let path = unsafe_name.parse().unwrap();
        assert!(!unix.addressable(&path));
    }
    assert!("../outside".parse::<RelPath>().is_err());
    assert!("a/.git/config".parse::<RelPath>().is_err());
}

#[test]
fn listing_checks_parent_and_filters_unaddressable_entries() {
    let workspace = WorkspaceDirectory::new("/worktree".to_owned()).unwrap();
    let directory = |path: &str| {
        serde_json::from_value(json!({
            "path": ".",
            "entries": [
                {"name": ".git", "path": ".git", "kind": "directory", "size": 0},
                {"name": "normal", "path": path, "kind": "file", "size": 15}
            ],
        }))
        .unwrap()
    };
    let root = RelPath::root();
    let listing = workspace.parse_listing(&root, directory("normal")).unwrap();
    assert_eq!(
        listing.entries,
        [DirEntry {
            name: "normal".to_owned(),
            kind: EntryKind::File,
            size: Some(15),
            ignored: false,
        }]
    );
    assert_eq!(
        workspace.parse_listing(&root, directory("../normal")),
        Err(FilesError::InvalidResponse)
    );
}

#[test]
fn a_save_uses_only_the_exact_paseo_revision_bound_to_the_read() {
    let workspace = WorkspaceDirectory::new("/worktree".to_owned()).unwrap();
    let other_workspace = WorkspaceDirectory::new("/other-worktree".to_owned()).unwrap();
    let same_file = "nested/same.txt".parse().unwrap();
    let other_file = "nested/other.txt".parse().unwrap();
    let file = serde_json::from_value(json!({
        "path": "nested/same.txt",
        "kind": "text",
        "encoding": "utf-8",
        "content": "é",
        "size": 2,
        "modifiedAt": "2026-12-02T05:50:00.000Z",
        "revision": "1:2:2:1234",
    }))
    .unwrap();
    let Preview::Text { revision, .. } = workspace.preview(&same_file, file).unwrap() else {
        panic!("fixture must open as text");
    };
    assert_eq!(
        workspace
            .write_message(&same_file, &revision, "new")
            .unwrap(),
        json!({
            "type": "fs.file.write.request",
            "cwd": "/worktree",
            "path": "nested/same.txt",
            "content": "new",
            "expectedModifiedAt": "2026-12-02T05:50:00.000Z",
            "expectedRevision": "1:2:2:1234",
        })
    );
    assert_eq!(
        other_workspace.write_message(&same_file, &revision, "new"),
        Err(FilesError::OutsideWorkspace)
    );
    assert_eq!(
        workspace.write_message(&other_file, &revision, "new"),
        Err(FilesError::OutsideWorkspace)
    );
}

#[test]
fn missing_revision_and_string_errors_never_turn_into_writes() {
    let workspace = WorkspaceDirectory::new("/worktree".to_owned()).unwrap();
    let path = "test.txt".parse().unwrap();
    assert_eq!(
        workspace.revision(&path, "2026-12-02T05:50:00.000Z".to_owned(), None),
        Err(FilesError::InvalidResponse)
    );
    assert_eq!(
        daemon_error(
            "ENOENT: no such file or directory, '/worktree/test.txt'",
            FilesError::ReadRefused
        ),
        FilesError::Missing
    );
    assert_eq!(
        write_transport_error(PaseoError::OutcomeUnknown),
        FilesError::SaveUnconfirmed
    );
    assert_eq!(
        write_transport_error(PaseoError::StaleGeneration),
        FilesError::Transport(PaseoError::StaleGeneration)
    );
}
