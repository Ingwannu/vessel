use std::fs;
use std::path::Path;

use serde_json::json;
use vessel_proto::{
    AgentEvent, ContentBlock, Delivery, ErrorCode, EventRecord, EventSeq, HarnessKind, Mark,
    SessionEvent, SessionId, SessionInfo, SessionStatus,
};

use super::{running, said, text};
use crate::agents::code;
use crate::support::{Fixture, ask, read_all, read_until, structured_spec, within};

mod adapters;

fn profile(fixture: &Fixture, home: &Path) {
    let settings = format!(
        "[profiles.recorded]\nharness = \"codex\"\nenv = {{ CODEX_HOME = {:?} }}\n",
        home.display().to_string(),
    );
    fs::write(fixture.data_dir().profiles_path(), settings).unwrap();
}

fn save(home: &Path, cwd: &Path, file_id: &str, metadata_id: &str, reply: &str, extra: &str) {
    let day = home.join("sessions/2026/11/30");
    fs::create_dir_all(&day).unwrap();
    let mut transcript = String::new();
    for row in [
        json!({"type": "session_meta", "payload": {"id": metadata_id, "cwd": cwd}}),
        json!({"type": "turn_context", "payload": {"ignored": "private model context"}}),
        json!({"type": "event_msg", "payload": {"type": "task_started", "turn_id": "first"}}),
        json!({"type": "event_msg", "payload": {"type": "user_message", "message": "plain"}}),
        json!({"type": "event_msg", "payload": {"type": "agent_message", "message": reply}}),
        json!({"type": "event_msg", "payload": {"type": "user_message", "message": "outside Vessel"}}),
        json!({"type": "event_msg", "payload": {"type": "agent_message", "message": extra}}),
    ] {
        transcript.push_str(&row.to_string());
        transcript.push('\n');
    }
    fs::write(
        day.join(format!("rollout-2026-11-30T01-00-00-{file_id}.jsonl")),
        transcript,
    )
    .unwrap();
}

async fn route_has_only_vessel_history(
    client: &vessel_client::NodeClient,
    id: SessionId,
    journal: &[EventRecord],
) {
    let mut stream = client.follow(id, EventSeq::ZERO).await.unwrap();
    let mut opened = Vec::new();
    while let Some(record) = stream.next().await {
        opened.push(record.unwrap());
    }
    assert_eq!(opened, journal);
}

async fn assert_codex_history_only_reopen(
    client: &vessel_client::NodeClient,
    before: &SessionInfo,
    journal: &[EventRecord],
) {
    let id = before.id;
    let mut stream = client.follow(id, EventSeq::ZERO).await.unwrap();
    let mut opened = Vec::new();
    read_until(&mut stream, &mut opened, |record| {
        said(std::slice::from_ref(record)) == "provider-only reply"
    })
    .await;
    let added = opened.strip_prefix(journal).unwrap();
    let [prompt, reply] = added else {
        panic!("only the two provider messages are added");
    };
    assert!(
        matches!(&prompt.event, SessionEvent::Agent { event: AgentEvent::UserMessageChunk { content: ContentBlock::Text { text } } } if text == "outside Vessel")
    );
    assert!(
        matches!(&reply.event, SessionEvent::Agent { event: AgentEvent::MessageChunk { content: ContentBlock::Text { text } } } if text == "provider-only reply")
    );
    assert_eq!(code(client.resume_session(id).await), ErrorCode::Conflict);
    assert_eq!(
        code(client.prompt(id, text("plain"), Delivery::Start).await),
        ErrorCode::Conflict
    );
    let after = client.session(id).await.unwrap();
    assert_eq!(after.id, before.id);
    assert_eq!(after.status, before.status);
    assert_eq!(after.ended_at, before.ended_at);
    assert_eq!(after.harness_session, before.harness_session);
    assert_eq!(after.marks, before.marks);
    route_has_only_vessel_history(client, id, &opened).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn opening_ended_chat_recovers_codex_messages_only_from_its_original_store() {
    within(async {
        let fixture = Fixture::with_codex();
        let cwd = fixture.cwd().join("checkout");
        let moved = fixture.cwd().join("moved-checkout");
        let original = fixture.user_home().join("original-codex");
        let other = fixture.user_home().join("other-codex");
        for directory in [&cwd, &original, &other] {
            fs::create_dir(directory).unwrap();
        }
        profile(&fixture, &original);
        let node = fixture.start().await;
        let client = fixture.connect(&node).await;
        let mut spec = structured_spec(&fixture, None)
            .with_profile("recorded".parse().unwrap())
            .with_cwd(cwd.clone());
        spec.harness = HarnessKind::Codex.into();
        let id = running(&client, spec).await;
        let mut stream = client.follow(id, EventSeq::ZERO).await.unwrap();
        assert_eq!(
            ask(&client, &mut stream, &mut Vec::new(), id, "plain").await,
            "echo: plain"
        );
        let native = client.session(id).await.unwrap().harness_session.unwrap();
        let native = native.as_str();
        let archived = client.mark(id, Mark::Archive).await.unwrap();
        assert!(archived.marks.archived_at.is_some());
        node.stop().await.unwrap();

        fs::rename(&cwd, &moved).unwrap();
        save(
            &original,
            &cwd,
            native,
            "different-handle",
            "echo: plain",
            "wrong handle",
        );
        save(
            &other,
            &cwd,
            native,
            native,
            "echo: plain",
            "different account",
        );
        let node = fixture.start().await;
        let client = fixture.connect(&node).await;
        let before = client.session(id).await.unwrap();
        let journal = read_all(&client, id).await;
        assert_eq!(said(&journal), "echo: plain");
        route_has_only_vessel_history(&client, id, &journal).await;

        save(
            &original,
            &cwd,
            native,
            native,
            "same prompt, different reply",
            "wrong history",
        );
        route_has_only_vessel_history(&client, id, &journal).await;
        save(
            &original,
            &cwd,
            native,
            native,
            "echo: plain",
            "provider-only reply",
        );
        profile(&fixture, &other);
        let _profiles = client.reload_profiles().await.unwrap();
        route_has_only_vessel_history(&client, id, &journal).await;

        profile(&fixture, &original);
        let _profiles = client.reload_profiles().await.unwrap();
        // A different store installed at the same path must also be refused.
        #[cfg(unix)]
        {
            let held = fixture.user_home().join("held-codex");
            fs::rename(&original, &held).unwrap();
            fs::rename(&other, &original).unwrap();
            route_has_only_vessel_history(&client, id, &journal).await;
            fs::rename(&original, &other).unwrap();
            fs::rename(&held, &original).unwrap();
        }
        assert_codex_history_only_reopen(&client, &before, &journal).await;

        fs::rename(&moved, &cwd).unwrap();
        assert_eq!(
            client.resume_session(id).await.unwrap().status,
            SessionStatus::Running
        );
        node.stop().await.unwrap();
    })
    .await;
}
