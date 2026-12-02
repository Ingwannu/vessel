//! Contract cases for opaque holder records and optional patch fields.
use serde_json::{json, to_value};

use super::{AgentPatch, Detail, ScheduleReply, Update, same_schedule};

#[test]
fn update_keeps_omissions_distinct_from_explicit_clears() {
    let patch = Update {
        name: Some(None),
        new_agent_config: Some(AgentPatch {
            model: Some(None),
            ..AgentPatch::default()
        }),
        ..Update::default()
    };
    assert_eq!(
        to_value(patch).map_err(|error| error.to_string()),
        Ok(json!({ "name": null, "newAgentConfig": { "model": null } }))
    );
}

#[test]
fn detail_preserves_daemon_keys_and_retained_output() {
    let reply = serde_json::from_value::<ScheduleReply<Detail>>(json!({
        "schedule": {
            "id": "sched-7CfP",
            "name": null,
            "prompt": "Summarize the isolated fixture.",
            "cadence": { "type": "every", "everyMs": 45001 },
            "target": { "type": "agent", "agentId": "cb268fcd-166a-4793-8136-59516603110a" },
            "status": "paused",
            "createdAt": "2026-01-01T00:00:00.000Z",
            "nextRunAt": null,
            "lastRunAt": "2026-01-01T00:00:00.000Z",
            "expiresAt": null,
            "maxRuns": null,
            "runs": [{
                "id": "run-opaque",
                "scheduledFor": "2026-01-01T00:00:00.000Z",
                "startedAt": "2026-01-01T00:00:00.000Z",
                "endedAt": "2026-01-01T00:00:01.000Z",
                "status": "succeeded",
                "agentId": null,
                "output": "captured output",
                "error": null
            }]
        }
    }));
    let detail = reply.ok().and_then(|reply| reply.schedule);
    assert_eq!(
        detail.as_ref().map(|detail| detail.summary.id.as_str()),
        Some("sched-7CfP")
    );
    assert_eq!(
        detail
            .as_ref()
            .and_then(|detail| detail.runs.first())
            .and_then(|run| run.output.as_deref()),
        Some("captured output")
    );
    let other_id = serde_json::from_value(json!("another-holder-record")).ok();
    assert!(
        detail
            .zip(other_id)
            .is_some_and(|(detail, other_id)| same_schedule(&other_id, detail.summary).is_err())
    );
}
