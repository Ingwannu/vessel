//! Exact terminal observations spanning restarts and retirement.

use chrono::{DateTime, TimeDelta, Utc};
use vessel_proto::scripts::ScriptEntry;
use vessel_proto::terminals::TerminalPlace;
use vessel_proto::{ProjectId, SessionStatus, TerminalId};

use super::*;

fn service(name: &str, created_at: DateTime<Utc>) -> TerminalInfo {
    TerminalInfo::new(
        TerminalId::random(),
        TerminalPlace::Project {
            project: ProjectId::random(),
            dir: None,
        },
        "fixture".into(),
        TerminalKind::Service {
            script: name.parse().unwrap(),
            command: "fixture-service".parse().unwrap(),
        },
        created_at,
    )
}

fn checkout(configured: &[&str], runs: Vec<TerminalInfo>) -> ScriptList {
    ScriptList {
        root: "fixture".into(),
        commands: ProjectCommands::Listed {
            setup: Vec::new(),
            teardown: Vec::new(),
            scripts: configured
                .iter()
                .map(|name| {
                    ScriptEntry::new(
                        name.parse().unwrap(),
                        ScriptKind::Service,
                        "fixture-service".parse().unwrap(),
                        None,
                        None,
                    )
                    .unwrap()
                })
                .collect(),
            terminals: Vec::new(),
            service_ports: None,
            digest: "a".repeat(64).parse().unwrap(),
            approved: true,
            last_approved: None,
        },
        runs,
    }
}

#[test]
fn service_status_keeps_one_live_owner_through_backoff_and_restart() {
    let earlier = DateTime::UNIX_EPOCH;
    let later = earlier.checked_add_signed(TimeDelta::seconds(1)).unwrap();
    let mut history = service("web", later);
    history.status = SessionStatus::Exited { code: Some(0) };
    history.service = Some(ServiceState::Exited { code: 0 });
    let mut current = service("web", earlier);
    current.service = Some(ServiceState::BackingOff {
        attempt: 1,
        code: Some(1),
        restart_at: later,
    });
    let backing_off = text(&checkout(&["web"], vec![history.clone(), current.clone()]));
    assert!(backing_off.contains(&format!("supervisor {}", current.id)));
    assert!(backing_off.contains("restarting"));
    assert!(!backing_off.contains(&history.id.to_string()));

    current.service = Some(ServiceState::Running {
        attempt: 2,
        since: later,
    });
    let running = text(&checkout(&["web"], vec![current.clone(), history]));
    assert!(running.contains(&format!("supervisor {}", current.id)));
    assert!(running.contains("service running (attempt 2)"));
    assert!(running.contains("health not observed"));
}

#[test]
fn service_status_retires_a_removed_ended_run_and_labels_history() {
    let now = DateTime::UNIX_EPOCH;
    let mut configured = service("configured", now);
    let mut removed = service("removed", now);
    let retiring = text(&checkout(
        &["configured", "idle"],
        vec![configured.clone(), removed.clone()],
    ));
    assert!(retiring.contains(&format!("supervisor {}", removed.id)));
    for run in [&mut configured, &mut removed] {
        run.status = SessionStatus::Exited { code: Some(0) };
        // The terminal's end flag invalidates a retained live phase.
        run.service = Some(ServiceState::Running {
            attempt: 1,
            since: now,
        });
    }
    let retired = text(&checkout(
        &["configured", "idle"],
        vec![configured.clone(), removed],
    ));
    assert!(retired.contains(&format!("last run {}", configured.id)));
    assert!(retired.contains("no recorded run"));
    assert!(!retired.contains("removed"));
    assert!(!retired.contains("supervisor"));
    assert!(!retired.contains("service running"));
}
