//! Configured idle rows and retained run observations use the same selector.

use super::*;
use vessel_proto::scripts::ScriptEntry;
use vessel_proto::terminals::TerminalPlace;
use vessel_proto::{SessionId, SessionStatus, TerminalId};

#[test]
fn live_removed_runs_survive_the_projection_and_ended_removed_runs_drop_out() {
    let folder = std::path::PathBuf::from("fixture");
    let place = TerminalPlace::Session {
        session: SessionId::random(),
    };
    let run = |name: &str, status| {
        let mut info = TerminalInfo::new(
            TerminalId::random(),
            place.clone(),
            folder.clone(),
            TerminalKind::Service {
                script: name.parse().unwrap(),
                command: "fixture-service".parse().unwrap(),
            },
            chrono::DateTime::UNIX_EPOCH,
        );
        info.status = status;
        info
    };
    let live = run("dev", SessionStatus::Running);
    let list = ScriptList {
        root: folder.clone(),
        commands: ProjectCommands::Listed {
            setup: Vec::new(),
            teardown: Vec::new(),
            scripts: vec![
                ScriptEntry::new(
                    "check".parse().unwrap(),
                    ScriptKind::Script,
                    "fixture-check".parse().unwrap(),
                    None,
                    None,
                )
                .unwrap(),
            ],
            terminals: Vec::new(),
            service_ports: None,
            digest: "a".repeat(64).parse().unwrap(),
            approved: true,
            last_approved: None,
        },
        runs: vec![
            live.clone(),
            run("dev", SessionStatus::Exited { code: Some(1) }),
            run("removed", SessionStatus::Exited { code: Some(0) }),
        ],
    };
    let shown = entries(&list);
    assert_eq!(
        shown.keys().map(|name| name.as_str()).collect::<Vec<_>>(),
        ["check", "dev"],
    );
    assert!(shown.values().next().unwrap().run.is_none());
    assert_eq!(shown.values().last().unwrap().run, Some(&live));
}
