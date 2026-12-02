use super::*;
use crate::composer_drafts::model::File;

fn base(snapshot: &Snapshot) -> Version {
    Version {
        present: snapshot.entry.is_some(),
        revision: snapshot.revision,
        id: snapshot.entry.as_ref().map(|entry| entry.id.clone()),
    }
}

fn input(text: &str, files: Vec<File>) -> Input {
    Input {
        text: DraftText::try_from(text.to_owned()).unwrap(),
        files,
        context: Vec::new(),
    }
}

fn key(node: &str, session: &str) -> Key {
    let json = serde_json::json!({ "kind": "session", "node": node, "session": session });
    serde_json::from_value(json).unwrap()
}

const NODE: &str = "504b8000-29c7-4d9d-b3b8-2fc641ea0d9a";
const OTHER_NODE: &str = "195f9381-7186-4f9b-903a-38413cc19594";
const SESSION: &str = "15ec56dc-65d2-4a38-afca-4d2e23a42b15";

#[test]
fn ordinary_bytes_and_text_survive_reopen_and_move_to_the_exact_session() {
    let dir = tempfile::tempdir().unwrap();
    let now = Utc::now();
    let mut shelf = Shelf::open(dir.path(), now).unwrap();
    let source = shelf.read(&Key::New, None, now).unwrap();
    let id = shelf
        .stage(b"synthetic image bytes", SystemTime::now())
        .unwrap();
    let file = File {
        id: id.clone(),
        name: "image.png".into(),
        mime: "image/png".into(),
        size: 21,
    };
    let saved = shelf
        .write(
            &Key::New,
            &base(&source),
            Lifecycle::Active,
            Some(input("keep this", vec![file])),
            now,
        )
        .unwrap();
    drop(shelf);

    let destination = key(NODE, SESSION);
    let sibling = key(OTHER_NODE, SESSION);
    let mut shelf = Shelf::open(dir.path(), now).unwrap();
    assert_eq!(
        shelf.file(&Key::New, &id).unwrap(),
        b"synthetic image bytes"
    );
    assert!(matches!(
        shelf.file(&sibling, &id),
        Err(ShelfError::Missing)
    ));
    let moved = shelf
        .move_to(&Key::New, &base(&saved), &destination, now)
        .unwrap();
    assert_eq!(moved.source.entry.unwrap().lifecycle, Lifecycle::Abandoned);
    assert_eq!(
        moved
            .destination
            .entry
            .unwrap()
            .input
            .unwrap()
            .text
            .as_str(),
        "keep this"
    );
    assert_eq!(
        shelf.file(&destination, &id).unwrap(),
        b"synthetic image bytes"
    );
    assert!(matches!(
        shelf.file(&Key::New, &id),
        Err(ShelfError::Missing)
    ));
}

#[test]
fn migration_and_finalization_preserve_new_edits_and_expire_only_tombstones() {
    let dir = tempfile::tempdir().unwrap();
    let now = Utc::now();
    let mut shelf = Shelf::open(dir.path(), now).unwrap();
    let legacy = || Some(DraftText::try_from("v1 draft".to_owned()).unwrap());
    let migrated = shelf.read(&Key::New, legacy(), now).unwrap();
    let original = migrated.entry.as_ref().unwrap();
    assert_eq!(original.input.as_ref().unwrap().text.as_str(), "v1 draft");
    let updated = shelf
        .write(
            &Key::New,
            &base(&migrated),
            Lifecycle::Active,
            Some(input("later", Vec::new())),
            now,
        )
        .unwrap();
    assert!(matches!(
        shelf.write(&Key::New, &base(&migrated), Lifecycle::Sent, None, now),
        Err(ShelfError::Conflict)
    ));
    let finalised = shelf
        .write(&Key::New, &base(&updated), Lifecycle::Abandoned, None, now)
        .unwrap();
    assert_eq!(finalised.entry.as_ref().unwrap().id, original.id);
    let sibling = key(NODE, SESSION);
    let initial = shelf.read(&sibling, None, now).unwrap();
    let _saved = shelf
        .write(
            &sibling,
            &base(&initial),
            Lifecycle::Active,
            Some(input("untouched", Vec::new())),
            now,
        )
        .unwrap();
    drop(shelf);

    let later = now.checked_add_signed(FINALIZED).unwrap();
    let mut shelf = Shelf::open(dir.path(), later).unwrap();
    let empty = shelf.read(&Key::New, legacy(), later).unwrap();
    assert!(empty.entry.is_none());
    assert!(matches!(
        shelf.write(
            &Key::New,
            &Version {
                revision: 0,
                present: false,
                id: None
            },
            Lifecycle::Active,
            Some(input("a delayed first write", Vec::new())),
            later,
        ),
        Err(ShelfError::Conflict)
    ));
    let replacement = shelf
        .write(
            &Key::New,
            &base(&empty),
            Lifecycle::Active,
            Some(input("fresh", Vec::new())),
            later,
        )
        .unwrap();
    assert_ne!(replacement.entry.unwrap().id, original.id);
    assert_eq!(
        shelf
            .read(&sibling, None, later)
            .unwrap()
            .entry
            .unwrap()
            .input
            .unwrap()
            .text
            .as_str(),
        "untouched"
    );
}

#[test]
fn collection_does_not_remove_bytes_retained_by_another_active_draft() {
    let dir = tempfile::tempdir().unwrap();
    let now = Utc::now();
    let mut shelf = Shelf::open(dir.path(), now).unwrap();
    let staged = SystemTime::now();
    let id = shelf.stage(b"x", staged).unwrap();
    let garbage = shelf.stage(b"y", staged).unwrap();
    let file = File {
        id: id.clone(),
        name: "one.txt".into(),
        size: 1,
        mime: "text/plain".into(),
    };
    let sibling = key(NODE, SESSION);
    let before = shelf.read(&sibling, None, now).unwrap();
    let _saved = shelf
        .write(
            &sibling,
            &base(&before),
            Lifecycle::Active,
            Some(input("", vec![file])),
            now,
        )
        .unwrap();
    let expires = staged
        .checked_add(STAGING.saturating_add(Duration::from_secs(1)))
        .unwrap();
    let _usage = shelf.collect(expires).unwrap();
    assert!(!shelf.blob(&garbage).unwrap().exists());
    assert_eq!(shelf.file(&sibling, &id).unwrap(), b"x");
}
