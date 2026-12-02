//! The schedule and saved-prompt tools (protocol 11, ADR 0033) end to end,
//! through a node in this process with `fake-acp` as Claude's adapter: an
//! agent keeps a heartbeat on its own session and a schedule that starts
//! sessions, lists, pauses, resumes and deletes them, reads their runs and
//! the saved prompts, and is refused what it may not do.

use serde_json::{Value, json};
use vessel_proto::automation::{CreatePrompt, RunOutcome};

use support::{Fixture, as_agent, owner, within};

#[cfg(test)]
#[path = "support/mcp.rs"]
mod support;

/// A refusal's text starts with the node's error code, as JSON.
fn refused(failed: bool, refusal: &Value, code: &str) {
    assert!(failed, "{refusal}");
    let text = refusal.as_str().unwrap_or_default();
    assert!(text.starts_with(&format!("\"{code}\"")), "{text}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_agent_keeps_schedules_of_its_own_and_reads_saved_prompts() {
    within(async {
        let fixture = Fixture::start().await;
        let owner = owner(&fixture).await;
        let (mut mcp, server, own_session) = as_agent(&owner).await;

        // A heartbeat: its own session, through its queue.
        let (failed, heartbeat) = mcp
            .call(
                "create_heartbeat",
                json!({ "every_secs": 3600, "prompt": "look again", "name": "pulse" }),
            )
            .await;
        assert!(!failed, "{heartbeat}");
        assert_eq!(
            heartbeat["definition"]["target"]["session"],
            json!(own_session),
            "{heartbeat}"
        );
        assert_eq!(heartbeat["defined_by"]["session"], json!(own_session));

        // A schedule that starts a session each run, on a cron in a zone.
        let (failed, nightly) = mcp
            .call(
                "create_schedule",
                json!({
                    "cron": "0 9 * * 1-5", "tz": "Asia/Seoul", "prompt": "plain",
                    "harness": "claude", "cwd": std::env::temp_dir()
                }),
            )
            .await;
        assert!(!failed, "{nightly}");
        assert_eq!(nightly["state"]["state"], "active", "{nightly}");

        let (failed, listed) = mcp.call("list_schedules", json!({})).await;
        assert!(!failed);
        assert_eq!(listed["schedules"].as_array().map(Vec::len), Some(2));
        let id = heartbeat["id"].clone();
        let (failed, hidden) = mcp.call("inspect_schedule", json!({ "id": id })).await;
        refused(failed, &hidden, "not_found");

        let (failed, paused) = mcp.call("pause_schedule", json!({ "schedule": id })).await;
        assert!(!failed, "{paused}");
        assert_eq!(paused["state"]["state"], "paused");
        let (failed, resumed) = mcp.call("resume_schedule", json!({ "schedule": id })).await;
        assert!(!failed, "{resumed}");
        let (failed, runs) = mcp.call("schedule_runs", json!({ "schedule": id })).await;
        assert!(!failed, "{runs}");
        assert_eq!(runs["runs"], json!([]));
        let (failed, _deleted) = mcp.call("delete_schedule", json!({ "schedule": id })).await;
        assert!(!failed);

        // A person's schedule is not the agent's to change.
        let persons = owner
            .create_schedule(
                serde_json::from_value(json!({
                    "cadence": { "kind": "every", "seconds": 3600 },
                    "target": { "kind": "session", "session": own_session },
                    "prompt": "from a person", "catch_up": "once"
                }))
                .unwrap(),
                false,
            )
            .await
            .unwrap();
        let (failed, refusal) = mcp
            .call("pause_schedule", json!({ "schedule": persons.id }))
            .await;
        refused(failed, &refusal, "forbidden");

        // Saved prompts: read, never written (no tool writes one).
        let saved = owner
            .create_prompt(CreatePrompt {
                name: "review".parse().unwrap(),
                text: "Review the open pull requests.".parse().unwrap(),
                project: None,
                session: None,
            })
            .await
            .unwrap();
        let (failed, prompts) = mcp.call("list_saved_prompts", json!({})).await;
        assert!(!failed, "{prompts}");
        assert_eq!(prompts["prompts"][0]["id"], json!(saved.id));

        drop(mcp);
        server.await.unwrap().unwrap();
        owner.kill(own_session).await.unwrap();
        fixture.node.stop().await.unwrap();
    })
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn inspection_connects_schedule_state_to_the_recorded_run_session() {
    within(async {
        let fixture = Fixture::start().await;
        let owner = owner(&fixture).await;
        let (mut mcp, server, own_session) = as_agent(&owner).await;
        let (failed, scheduled) = mcp
            .call(
                "create_schedule",
                json!({
                    "every_secs": 3600, "name": "inspect-fixture",
                    "harness": "claude", "cwd": std::env::temp_dir(), "prompt": "plain"
                }),
            )
            .await;
        assert!(!failed, "{scheduled}");
        let schedule = serde_json::from_value(scheduled["id"].clone()).unwrap();
        // The fixture's owner runs only the fake harness. The agent tool
        // itself remains a read, independent of who started this run.
        let run = owner.run_schedule(schedule).await.unwrap();
        let RunOutcome::Started { session } = run.outcome else {
            panic!("expected a synthetic session: {run:?}");
        };
        let (failed, inspected) = mcp
            .call("inspect_schedule", json!({ "id": schedule }))
            .await;
        assert!(!failed, "{inspected}");
        assert_eq!(inspected["schedule"]["id"], json!(schedule));
        assert_eq!(
            inspected["schedule"]["definition"]["name"],
            "inspect-fixture"
        );
        assert_eq!(inspected["schedule"]["state"]["state"], "active");
        assert_eq!(inspected["runs"].as_array().map(Vec::len), Some(1));
        assert_eq!(inspected["runs"][0]["number"], json!(run.number));
        assert_eq!(inspected["runs"][0]["outcome"]["session"], json!(session));

        drop(mcp);
        server.await.unwrap().unwrap();
        owner.kill(own_session).await.unwrap();
        fixture.node.stop().await.unwrap();
    })
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn schedule_profiles_discover_named_launches_without_environment_metadata() {
    within(async {
        let fixture = Fixture::start_with(|_, data| {
            std::fs::write(
                data.join("profiles.toml"),
                r#"
[profiles.inspection]
harness = "claude"
label = "Inspection fixture"
env = { VESSEL_FIXTURE = "fixture-only" }

[profiles.other]
harness = "codex"
"#,
            )
            .unwrap();
        })
        .await;
        let owner = owner(&fixture).await;
        let (mut mcp, server, own_session) = as_agent(&owner).await;
        let (failed, reply) = mcp
            .call("list_profiles", json!({ "harness": "claude" }))
            .await;
        assert!(!failed, "{reply}");
        let profiles = reply["profiles"].as_array().unwrap();
        let inspection = profiles
            .iter()
            .find(|row| row["name"] == "inspection")
            .unwrap();
        assert_eq!(inspection["label"], "Inspection fixture");
        assert!(profiles.iter().all(|row| row["name"] != "other"));
        assert!(inspection.get("sets").is_none());
        assert!(!inspection.to_string().contains("fixture-only"));

        drop(mcp);
        server.await.unwrap().unwrap();
        owner.kill(own_session).await.unwrap();
        fixture.node.stop().await.unwrap();
    })
    .await;
}
