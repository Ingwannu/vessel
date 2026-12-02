//! The name index used by Files after a node-acknowledged path change.

use std::sync::Arc;

use vessel_proto::workspace::{RelPath, WorkspaceRoot, WriteExpect};

use super::{Fixture, WorkspaceError};
use crate::transfers::Holder;

async fn names(fixture: &Fixture, root: WorkspaceRoot, query: &str) -> Vec<RelPath> {
    fixture
        .workspaces
        .find_files(Holder::Owner, root, &query.parse().unwrap(), None, None)
        .await
        .unwrap()
        .matches
        .into_iter()
        .map(|found| found.path)
        .collect()
}

#[tokio::test]
async fn confirmed_rename_updates_only_its_workspace_name_index() {
    let fixture = Fixture::new().await;
    let project = fixture.project("rename-search", None).await;
    let sibling = fixture.project("other-search", None).await;
    let root = WorkspaceRoot::Project {
        project: project.id,
    };
    let other = WorkspaceRoot::Project {
        project: sibling.id,
    };
    let old: RelPath = "README.md".parse().unwrap();
    let new: RelPath = "guide.txt".parse().unwrap();
    let occupied: RelPath = "occupied.txt".parse().unwrap();
    std::fs::write(project.root.join(occupied.as_str()), "keep this").unwrap();

    let ws = &fixture.workspaces;
    let source = ws.resolve(root).await.unwrap().root;
    let neighbor = ws.resolve(other).await.unwrap().root;
    let first = ws.indexes.get(ws.git.as_ref(), &source).await;
    let sibling_index = ws.indexes.get(ws.git.as_ref(), &neighbor).await;
    assert_eq!(
        names(&fixture, root, "readme").await.as_slice(),
        std::slice::from_ref(&old),
    );
    assert!(names(&fixture, root, "guide").await.is_empty());

    assert!(matches!(
        ws.rename_path(root, &old, &occupied).await,
        Err(WorkspaceError::Conflict(_))
    ));
    assert!(Arc::ptr_eq(
        &first,
        &ws.indexes.get(ws.git.as_ref(), &source).await
    ));
    assert_eq!(
        names(&fixture, root, "readme").await.as_slice(),
        std::slice::from_ref(&old),
    );
    assert_eq!(
        std::fs::read_to_string(project.root.join(occupied.as_str())).unwrap(),
        "keep this"
    );

    ws.rename_path(root, &old, &new).await.unwrap();
    assert!(names(&fixture, root, "readme").await.is_empty());
    assert_eq!(names(&fixture, root, "guide").await, [new]);
    assert!(Arc::ptr_eq(
        &sibling_index,
        &ws.indexes.get(ws.git.as_ref(), &neighbor).await
    ));
    assert_eq!(names(&fixture, other, "readme").await, [old]);
}

#[tokio::test]
async fn confirmed_create_only_write_updates_only_its_workspace_name_index() {
    let fixture = Fixture::new().await;
    let ws = &fixture.workspaces;
    let empty = fixture.path().join("empty-search-root");
    std::fs::create_dir(&empty).unwrap();
    let project = ws.add_project(empty, None).await.unwrap();
    let sibling = fixture.project("other-search", None).await;
    let root = WorkspaceRoot::Project {
        project: project.id,
    };
    let other = WorkspaceRoot::Project {
        project: sibling.id,
    };
    let source = ws.resolve(root).await.unwrap().root;
    let neighbor = ws.resolve(other).await.unwrap().root;
    let file: RelPath = "guide.txt".parse().unwrap();
    let folder: RelPath = "empty-folder".parse().unwrap();

    assert!(names(&fixture, root, "guide").await.is_empty());
    let first = ws.indexes.get(ws.git.as_ref(), &source).await;
    let sibling_index = ws.indexes.get(ws.git.as_ref(), &neighbor).await;

    ws.create_dir(root, &folder).await.unwrap();
    assert!(names(&fixture, root, "empty-folder").await.is_empty());
    assert!(Arc::ptr_eq(
        &first,
        &ws.indexes.get(ws.git.as_ref(), &source).await
    ));

    let version = ws
        .write_file(root, &file, String::new(), WriteExpect::Absent)
        .await
        .unwrap();
    assert_eq!(version.size, 0);
    assert_eq!(
        names(&fixture, root, "guide").await.as_slice(),
        std::slice::from_ref(&file),
    );
    let created = ws.indexes.get(ws.git.as_ref(), &source).await;
    assert!(!Arc::ptr_eq(&first, &created));

    assert!(matches!(
        ws.write_file(root, &file, "conflict".to_owned(), WriteExpect::Absent)
            .await,
        Err(WorkspaceError::Conflict(_))
    ));
    assert!(Arc::ptr_eq(
        &created,
        &ws.indexes.get(ws.git.as_ref(), &source).await
    ));
    let unchanged = ws
        .read_file(
            vessel_proto::workspace::ReadFile {
                root,
                path: file.clone(),
                offset: 0,
                limit: None,
            },
            &tokio_util::sync::CancellationToken::new(),
        )
        .await
        .unwrap();
    assert_eq!(unchanged.version, version);
    assert_eq!(names(&fixture, root, "guide").await, [file]);
    assert!(Arc::ptr_eq(
        &sibling_index,
        &ws.indexes.get(ws.git.as_ref(), &neighbor).await
    ));
}
