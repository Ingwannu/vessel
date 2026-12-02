use std::fs;
use std::path::Path;

use serde_json::{Value, json};
use vessel_harness::fakes::{Role, claude_project, install};
use vessel_proto::{
    Delivery, ErrorCode, EventRecord, EventSeq, HarnessKind, HarnessSessionId, Mark, SessionId,
    SessionStatus,
};
use vessel_testkit::Fake;

use super::super::{running, said, text};
use super::{profile, route_has_only_vessel_history};
use crate::agents::code;
use crate::support::{Fixture, ask, read_all, structured_spec, within};

async fn seed(
    client: &vessel_client::NodeClient,
    fixture: &Fixture,
    harness: HarnessKind,
    cwd: &Path,
) -> (SessionId, HarnessSessionId) {
    let mut spec = structured_spec(fixture, None)
        .with_cwd(cwd.to_owned())
        .with_profile("recorded".parse().unwrap());
    spec.harness = harness.into();
    let id = running(client, spec).await;
    let mut stream = client.follow(id, EventSeq::ZERO).await.unwrap();
    assert_eq!(
        ask(client, &mut stream, &mut Vec::new(), id, "plain").await,
        "echo: plain"
    );
    let original = client.session(id).await.unwrap();
    (id, original.harness_session.unwrap())
}

async fn open(client: &vessel_client::NodeClient, id: SessionId) -> Vec<EventRecord> {
    let mut stream = client.follow(id, EventSeq::ZERO).await.unwrap();
    let mut records = Vec::new();
    while let Some(record) = stream.next().await {
        records.push(record.unwrap());
    }
    records
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn reopening_paginated_codex_reads_both_pages_and_rejects_a_repeated_cursor() {
    within(async {
        let fixture = Fixture::new();
        let acp = Fake::Acp.path().unwrap();
        let native = Fake::CodexAppServer.path().unwrap();
        drop(install(fixture.bin(), HarnessKind::Codex, Role::Structured, &acp).unwrap());
        drop(install(fixture.bin(), HarnessKind::Codex, Role::Terminal, &native).unwrap());
        let home = fixture.user_home().join("recorded-codex");
        let cwd = fixture.cwd().join("checkout");
        let moved = fixture.cwd().join("moved-checkout");
        fs::create_dir(&home).unwrap();
        fs::create_dir(&cwd).unwrap();
        profile(&fixture, &home);
        let node = fixture.start().await;
        let owner = fixture.connect(&node).await;
        let (id, source) = seed(&owner, &fixture, HarnessKind::Codex, &cwd).await;
        node.stop().await.unwrap();
        let node = fixture.start().await;
        let owner = fixture.connect(&node).await;
        let before = read_all(&owner, id).await;

        fs::rename(&cwd, &moved).unwrap();
        let scenario = home.join("vessel-saved-codex-history.json");
        let save = |repeated| {
            fs::write(&scenario, json!({"id": source.as_str(), "cwd": cwd, "reply": "saved second page", "repeatCursor": repeated}).to_string()).unwrap();
        };
        save(true);
        route_has_only_vessel_history(&owner, id, &before).await;
        save(false);
        let reopened = open(&owner, id).await;
        assert_eq!(said(reopened.strip_prefix(before.as_slice()).unwrap()), "saved second page");
        assert_eq!(owner.session(id).await.unwrap().harness_session, Some(source));
        assert_eq!(code(owner.resume_session(id).await), ErrorCode::Conflict);
        assert_eq!(code(owner.prompt(id, text("plain"), Delivery::Start).await), ErrorCode::Conflict);
        route_has_only_vessel_history(&owner, id, &reopened).await;

        fs::rename(&moved, &cwd).unwrap();
        assert_eq!(owner.resume_session(id).await.unwrap().status, SessionStatus::Running);
        node.stop().await.unwrap();
    }).await;
}

fn claude_line(kind: &str, cwd: &Path, id: &str, text: &str, sidechain: bool) -> Value {
    json!({"type": kind, "cwd": cwd, "sessionId": id, "isSidechain": sidechain,
        "message": {"role": kind, "content": [{"type": "text", "text": text}]}})
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn reopening_archived_claude_reads_only_its_own_visible_transcript() {
    within(async {
        let fixture = Fixture::new();
        let home = fixture.user_home().join("recorded-claude");
        let cwd = fixture.cwd().join("checkout");
        let moved = fixture.cwd().join("moved-checkout");
        fs::create_dir(&cwd).unwrap();
        let project = claude_project(&home, &cwd).unwrap();
        fs::create_dir_all(&project).unwrap();
        fs::write(
            fixture.data_dir().profiles_path(),
            format!(
                "[profiles.recorded]\nharness = \"claude\"\nenv = {{ CLAUDE_CONFIG_DIR = {:?} }}\n",
                home.display().to_string()
            ),
        )
        .unwrap();
        let node = fixture.start().await;
        let owner = fixture.connect(&node).await;
        let (id, source) = seed(&owner, &fixture, HarnessKind::ClaudeCode, &cwd).await;
        let archived = owner.mark(id, Mark::Archive).await.unwrap();
        assert!(archived.marks.archived_at.is_some());
        node.stop().await.unwrap();
        let node = fixture.start().await;
        let owner = fixture.connect(&node).await;
        let before = read_all(&owner, id).await;

        fs::rename(&cwd, &moved).unwrap();
        let file = project.join(format!("{source}.jsonl"));
        let save = |line_id: &str| {
            let native = source.as_str();
            let mut data = String::new();
            for row in [
                claude_line("user", &cwd, native, "plain", false),
                claude_line("assistant", &cwd, native, "echo: plain", false),
                claude_line("assistant", &cwd, "child", "private child transcript", true),
                claude_line("user", &cwd, native, "later question", false),
                claude_line("assistant", &cwd, line_id, "saved Claude reply", false),
            ] {
                data.push_str(&row.to_string());
                data.push('\n');
            }
            fs::write(&file, data).unwrap();
        };
        save("different-claude-conversation");
        route_has_only_vessel_history(&owner, id, &before).await;
        save(source.as_str());
        let reopened = open(&owner, id).await;
        assert_eq!(
            said(reopened.strip_prefix(before.as_slice()).unwrap()),
            "saved Claude reply"
        );
        assert!(owner.session(id).await.unwrap().marks.archived_at.is_some());
        assert_eq!(code(owner.resume_session(id).await), ErrorCode::Conflict);
        route_has_only_vessel_history(&owner, id, &reopened).await;

        fs::rename(&moved, &cwd).unwrap();
        assert_eq!(
            owner.resume_session(id).await.unwrap().status,
            SessionStatus::Running
        );
        node.stop().await.unwrap();
    })
    .await;
}
