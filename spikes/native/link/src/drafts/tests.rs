//! The drafts' file: owner-only, versioned, and a file that does not read
//! is set aside rather than lost.

use std::path::PathBuf;

use chrono::Utc;
use vessel_app_view::composer::drafts::{DraftKey, Drafts};
use vessel_proto::SessionId;

use super::*;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("vessel-app-drafts-{}-{name}", std::process::id()));
    drop(std::fs::remove_dir_all(&dir));
    dir.join("state").join(FILE)
}

fn some_drafts() -> (Drafts, SessionId) {
    let session = SessionId::random();
    let mut drafts = Drafts::default();
    let _new = drafts.keep(DraftKey::New, "a new chat, half typed", Utc::now());
    let _session = drafts.keep(
        DraftKey::Session { session },
        "그리고 테스트도 돌려 줘",
        Utc::now(),
    );
    (drafts, session)
}

#[test]
fn drafts_written_read_back_per_composer() {
    let path = scratch("roundtrip");
    let (drafts, session) = some_drafts();
    save_at(&path, &drafts).unwrap();
    let read = load_at(&path);
    assert_eq!(read.text(DraftKey::New), "a new chat, half typed");
    assert_eq!(
        read.text(DraftKey::Session { session }),
        "그리고 테스트도 돌려 줘"
    );
    assert_eq!(
        read.text(DraftKey::Session {
            session: SessionId::random()
        }),
        ""
    );
}

#[cfg(unix)]
#[test]
fn the_file_is_owner_only_in_an_owner_only_folder() {
    use std::os::unix::fs::PermissionsExt as _;

    let path = scratch("modes");
    let (drafts, _) = some_drafts();
    save_at(&path, &drafts).unwrap();
    let mode = |path: &Path| std::fs::metadata(path).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode(&path), 0o600);
    assert_eq!(mode(path.parent().unwrap()), 0o700);
    save_at(&path, &drafts).unwrap();
    assert_eq!(mode(&path), 0o600, "rewritten");
    assert!(!path.with_extension("json.tmp").exists());
}

#[test]
fn a_file_that_does_not_read_is_set_aside_not_lost() {
    let path = scratch("unread");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, b"{ \"version\": 99, \"drafts\": {} }").unwrap();
    assert!(load_at(&path).is_empty());
    let aside = path.with_extension("json.unread");
    assert!(aside.exists(), "kept for the person");
    assert!(!path.exists());
    // The next write does not touch what was set aside.
    let (drafts, _) = some_drafts();
    save_at(&path, &drafts).unwrap();
    assert_eq!(
        std::fs::read(&aside).unwrap(),
        b"{ \"version\": 99, \"drafts\": {} }"
    );
}

#[test]
fn a_missing_file_is_no_drafts() {
    assert!(load_at(&scratch("missing")).is_empty());
}

#[test]
fn workspace_text_and_confirmed_close_survive_ordered_checkpoint_reopen() {
    let path = scratch("workspace-close");
    let node = vessel_proto::NodeId::random();
    let workspace = vessel_proto::WorkspaceId::random();
    let draft = |id| DraftKey::Workspace {
        node,
        workspace,
        draft: id,
    };
    let one = draft(vessel_app_view::layout::DraftId::random());
    let two = draft(vessel_app_view::layout::DraftId::random());
    let now = Utc::now();
    let mut drafts = Drafts::default();
    let _one = drafts.keep(one, "original workspace input", now);
    let _two = drafts.keep(two, "other workspace input", now);
    save_at(&path, &drafts).unwrap();
    let mut loaded = load_at(&path);
    assert_eq!(loaded.text(one), "original workspace input");
    assert_eq!(loaded.text(two), "other workspace input");

    loaded.abandon_workspace(one, now);
    save_at(&path, &loaded).unwrap();
    let mut loaded = load_at(&path);
    assert!(loaded.is_abandoned(one));
    let _stale = loaded.keep(one, "late editor callback", now);
    assert_eq!(loaded.text(one), "");
    assert_eq!(loaded.text(two), "other workspace input");
    // As with the existing draft-store policy, final markers are bounded
    // and expire. The remembered tab and byte manifest have their own keys.
    loaded.prune(
        now.checked_add_signed(chrono::TimeDelta::minutes(5))
            .unwrap(),
    );
    assert!(!loaded.is_abandoned(one));
    assert_eq!(loaded.text(two), "other workspace input");
}
