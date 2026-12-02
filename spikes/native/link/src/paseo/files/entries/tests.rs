//! Confirmed scope and exact result handling for the pinned entry RPCs.

use super::*;

fn path(value: &str) -> RelPath {
    value.parse().unwrap()
}

fn reply(value: Value) -> Reply {
    serde_json::from_value(value).unwrap()
}

#[test]
fn creates_a_child_only_in_the_exact_selected_parent() {
    let directory = WorkspaceDirectory::new("/fixture".to_owned()).unwrap();
    let parent = RelPath::root();
    let request = directory
        .entry_request(&EntryMutation::Create {
            parent,
            name: "nested".to_owned(),
            kind: NewEntryKind::Directory,
        })
        .unwrap();
    assert_eq!(
        request.message,
        json!({
            "type": "fs.entry.create.request",
            "cwd": "/fixture",
            "parentPath": ".",
            "kind": "directory",
            "name": "nested",
        })
    );
    assert_eq!(
        directory.entry_result(
            request.change,
            reply(json!({
                "cwd": "/fixture", "parentPath": ".", "path": "nested",
                "success": true, "error": null,
            }))
        ),
        Ok(EntryChange::Created(path("nested")))
    );
}

#[test]
fn rejects_root_mutation_and_names_the_daemon_would_reinterpret() {
    let directory = WorkspaceDirectory::new("/fixture".to_owned()).unwrap();
    let source = path("nested/file");
    for name in [
        "",
        "../elsewhere",
        "other/file",
        r"other\file",
        " file",
        "name\u{feff}",
        ".git",
    ] {
        let renamed = EntryMutation::Rename {
            path: source.clone(),
            name: name.to_owned(),
        };
        assert!(matches!(
            directory.entry_request(&renamed),
            Err(MutationError::InvalidName)
        ));
    }
    let root_delete = EntryMutation::Delete {
        path: RelPath::root(),
    };
    assert!(matches!(
        directory.entry_request(&root_delete),
        Err(MutationError::Files(FilesError::OutsideWorkspace))
    ));
}

#[test]
fn reply_must_confirm_both_sides_of_a_same_parent_rename() {
    let directory = WorkspaceDirectory::new("/fixture".to_owned()).unwrap();
    let rename = || {
        directory
            .entry_request(&EntryMutation::Rename {
                path: path("nested/file"),
                name: "File".to_owned(),
            })
            .unwrap()
    };
    let result = |cwd: &str, target: &str| -> Result<EntryChange, MutationError> {
        directory.entry_result(
            rename().change,
            reply(json!({
                "cwd": cwd, "path": "nested/file", "renamedPath": target,
                "success": true, "error": null,
            })),
        )
    };
    assert_eq!(
        result("/other", "nested/File"),
        Err(MutationError::Unconfirmed)
    );
    assert_eq!(
        result("/fixture", "other/File"),
        Err(MutationError::Unconfirmed)
    );
    assert_eq!(
        result("/fixture", "nested/File"),
        Ok(EntryChange::Renamed {
            from: path("nested/file"),
            to: path("nested/File")
        })
    );
}

#[test]
fn confirmed_refusal_and_unknown_effect_are_distinct() {
    let directory = WorkspaceDirectory::new("/fixture".to_owned()).unwrap();
    let delete = directory
        .entry_request(&EntryMutation::Delete {
            path: path("missing"),
        })
        .unwrap();
    assert_eq!(
        directory.entry_result(
            delete.change,
            reply(json!({
                "cwd": "/fixture", "path": "missing", "success": false,
                "error": "File or folder no longer exists",
            }))
        ),
        Err(MutationError::Files(FilesError::Missing))
    );
    assert_eq!(
        refusal("\"existing\" already exists"),
        MutationError::Exists
    );
    assert_eq!(
        transport_error(PaseoError::OutcomeUnknown),
        MutationError::Unconfirmed
    );
}
