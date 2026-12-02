//! Inspect uses the selected authenticated node's snapshot for an exact session.

use std::sync::Arc;

use chrono::Utc;
use vessel_node::DataDir;
use vessel_proto::{
    EventRecord, EventSeq, HarnessKind, ProfileName, SessionEvent, SessionId, SessionInfo,
    SessionMode, SessionSpec, SessionStatus, SessionTitle, TerminalSize,
};
use vessel_store::{Store, StoreConfig};

use super::{Fixture, within};

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn session_inspect_reports_the_selected_nodes_metadata_for_the_same_id() {
    within(async {
        let id = SessionId::random();
        let left = seeded(id, "Left fixture", "left-profile").await;
        let right = seeded(id, "Right fixture", "right-profile").await;
        let text_id = id.to_string();
        let prefix = text_id.get(..8).unwrap();

        let selected = right.vessel(&["session", "inspect", prefix], b"").await;
        assert!(selected.ok, "{}", selected.stderr);
        assert!(
            selected
                .stdout
                .contains(&format!("Node: {}\n", right.node().info().id))
        );
        assert!(selected.stdout.contains(&format!("Session: {id}\n")));
        assert!(selected.stdout.contains("Title: Right fixture\n"));
        assert!(selected.stdout.contains("Profile: right-profile\n"));
        assert!(selected.stdout.contains("Mode: terminal\nStatus: failed\n"));
        assert!(!selected.stdout.contains("private-fixture-argument"));
        assert!(!selected.stdout.contains("private-fixture-failure"));
        assert!(!selected.stdout.contains("left-profile"));

        let exact = left.vessel(&["session", "inspect", &text_id], b"").await;
        assert!(exact.ok, "{}", exact.stderr);
        assert!(
            exact
                .stdout
                .contains(&format!("Node: {}\n", left.node().info().id))
        );
        assert!(exact.stdout.contains("Title: Left fixture\n"));
        assert!(exact.stdout.contains("Profile: left-profile\n"));
        assert!(!exact.stdout.contains("right-profile"));
        let unknown = SessionId::random().to_string();
        let missing = left.vessel(&["session", "inspect", &unknown], b"").await;
        assert!(!missing.ok);
        assert!(missing.stdout.is_empty());

        right.stop().await;
        left.stop().await;
    })
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sessions_status_priority_uses_the_selected_nodes_current_buckets() {
    within(async {
        let failed = SessionId::random();
        let done = SessionId::random();
        let fixture = Fixture::start()
            .await
            .restart_after(|dir| async move {
                let store = Store::open(&dir, StoreConfig::default())
                    .await
                    .unwrap()
                    .store;
                for (id, created, status) in [
                    (failed, 1, SessionStatus::failed("fixture")),
                    (done, 2, SessionStatus::Exited { code: Some(0) }),
                ] {
                    let at = chrono::DateTime::from_timestamp(created, 0).unwrap();
                    let mode = SessionMode::Terminal {
                        args: Vec::new(),
                        size: TerminalSize::default(),
                    };
                    let spec = SessionSpec::new(HarnessKind::ClaudeCode, mode);
                    store
                        .create_session(SessionInfo::new(id, spec, at))
                        .await
                        .unwrap();
                    store
                        .append(
                            id,
                            vec![Arc::new(EventRecord {
                                seq: EventSeq::ZERO,
                                at,
                                event: SessionEvent::Status { status },
                            })],
                        )
                        .await
                        .unwrap();
                }
                store.close().await;
            })
            .await;
        let normal = fixture.vessel(&["sessions"], b"").await;
        assert!(normal.ok, "{}", normal.stderr);
        assert!(
            normal.stdout.starts_with(&done.to_string()),
            "{}",
            normal.stdout
        );
        let priority = fixture
            .vessel(&["sessions", "--status-priority"], b"")
            .await;
        assert!(priority.ok, "{}", priority.stderr);
        assert!(
            priority.stdout.starts_with(&failed.to_string()),
            "{}",
            priority.stdout
        );
        fixture.stop().await;
    })
    .await;
}

async fn seeded(id: SessionId, title: &str, profile: &str) -> Fixture {
    let title = title.parse::<SessionTitle>().unwrap();
    let profile = profile.parse::<ProfileName>().unwrap();
    Fixture::start()
        .await
        .restart_after(|dir| seed(dir, id, title, profile))
        .await
}

async fn seed(dir: DataDir, id: SessionId, title: SessionTitle, profile: ProfileName) {
    let store = Store::open(&dir, StoreConfig::default())
        .await
        .unwrap()
        .store;
    let mode = SessionMode::Terminal {
        args: vec!["private-fixture-argument".to_owned()],
        size: TerminalSize::default(),
    };
    let mut spec = SessionSpec::new(HarnessKind::ClaudeCode, mode);
    spec.title = Some(title);
    spec.profile = Some(profile);
    let at = Utc::now();
    store
        .create_session(SessionInfo::new(id, spec, at))
        .await
        .unwrap();
    let failed = Arc::new(EventRecord {
        seq: EventSeq::new(0),
        at,
        event: SessionEvent::Status {
            status: SessionStatus::failed("private-fixture-failure"),
        },
    });
    store.append(id, vec![failed]).await.unwrap();
}
