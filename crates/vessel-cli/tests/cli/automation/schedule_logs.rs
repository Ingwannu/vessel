//! CLI history formatting over the selected node's existing framed read RPCs.

use chrono::{DateTime, TimeDelta};
use futures_util::{SinkExt as _, StreamExt as _};
use tokio::net::{TcpListener, TcpStream};
use tokio_tungstenite::{WebSocketStream, tungstenite::Message};
use vessel_proto::automation::{
    Cadence, CatchUp, ListRuns, RunArchive, RunEnd, RunError, RunList, RunNumber, RunOutcome,
    RunTrigger, ScheduleDefinition, ScheduleInfo, ScheduleRun, ScheduleState, ScheduleTarget,
};
use vessel_proto::{
    Call, ClientFrame, Creator, ErrorCode, NodeId, NodeInfo, NodeState, Outcome, PROTOCOL_VERSION,
    ProtocolRange, ProtocolVersion, Reply, Request as _, ScheduleId, ServerFrame, SessionId,
    StopReason, Welcome, WireError,
};

use crate::support::{Ran, vessel_in, within};

#[tokio::test]
async fn schedule_logs_json_preserves_typed_runs_and_the_legacy_text() {
    within(async {
        let schedule = schedule();
        let runs = history();
        let history = || Outcome::Ok(Reply::ListRuns(RunList { runs: runs.clone() }));
        let json = exercise("logs", &["--json"], &schedule, PROTOCOL_VERSION, history()).await;
        assert!(json.ok, "{}", json.stderr);
        assert_eq!(
            serde_json::from_str::<Vec<ScheduleRun>>(&json.stdout).unwrap(),
            runs
        );

        let text = exercise("runs", &[], &schedule, PROTOCOL_VERSION, history()).await;
        assert!(text.ok, "{}", text.stderr);
        let mut lines = text.stdout.lines();
        let failed = lines.next().unwrap();
        let cancelled = lines.next().unwrap();
        assert!(failed.starts_with("#2  ") && failed.contains("failed: fixture error…"));
        assert!(cancelled.starts_with("#1  ") && cancelled.contains("Cancelled"));
        assert!(lines.next().is_none());
    })
    .await;
}

#[tokio::test]
async fn schedule_logs_json_distinguishes_empty_history_from_a_refused_read() {
    within(async {
        let schedule = schedule();
        let version = ListRuns::METHOD.since().unwrap();
        let empty = exercise(
            "runs",
            &["-o", "json"],
            &schedule,
            version,
            Outcome::Ok(Reply::ListRuns(RunList { runs: Vec::new() })),
        )
        .await;
        assert!(empty.ok, "{}", empty.stderr);
        assert_eq!(empty.stdout, "[]\n");

        let refusal = WireError::new(
            ErrorCode::NotFound,
            "fixture schedule is no longer available",
        );
        let failed = exercise(
            "logs",
            &["--json"],
            &schedule,
            version,
            Outcome::Err(refusal),
        )
        .await;
        assert!(!failed.ok && failed.stdout.is_empty());
        assert!(
            failed
                .stderr
                .contains("fixture schedule is no longer available")
        );
    })
    .await;
}

#[tokio::test]
async fn schedule_logs_admits_checked_output_only_on_a_capable_peer() {
    use vessel_proto::automation::{RunOutput, SCHEDULE_RUN_OUTPUT_PROTOCOL};

    within(async {
        let schedule = schedule();
        let old = ProtocolVersion::new(52);
        let runs = history();
        let old_reply = Outcome::Ok(Reply::ListRuns(RunList { runs: runs.clone() }));
        let old_logs = exercise("logs", &["--json"], &schedule, old, old_reply).await;
        assert!(
            old_logs.ok && !old_logs.stdout.contains("\"output\""),
            "{}",
            old_logs.stderr
        );
        if let Some(protocol) = SCHEDULE_RUN_OUTPUT_PROTOCOL {
            let mut with_reply = runs;
            with_reply.last_mut().unwrap().output =
                Some(RunOutput::try_from("Only this run\nSecond line".to_owned()).unwrap());
            let outcome = || {
                Outcome::Ok(Reply::ListRuns(RunList {
                    runs: with_reply.clone(),
                }))
            };
            let json = exercise("logs", &["--json"], &schedule, protocol, outcome()).await;
            assert!(json.ok, "{}", json.stderr);
            assert_eq!(
                serde_json::from_str::<Vec<ScheduleRun>>(&json.stdout).unwrap(),
                with_reply
            );
            let text = exercise("logs", &[], &schedule, protocol, outcome()).await;
            assert!(
                text.ok && text.stdout.contains("\n  Only this run\n  Second line\n"),
                "{}",
                text.stderr
            );
        }
    })
    .await;
}

async fn exercise(
    command: &str,
    flags: &[&str],
    schedule: &ScheduleInfo,
    protocol: ProtocolVersion,
    history: Outcome,
) -> Ran {
    let data = tempfile::tempdir().unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap().to_string();
    let id = schedule.id.to_string();
    let mut args = vec![
        "--node",
        &address,
        "--token",
        "fixture-token",
        "schedule",
        command,
        &id,
    ];
    args.extend_from_slice(flags);
    let (ran, ()) = tokio::join!(
        vessel_in(data.path(), &args, b""),
        answer(&listener, protocol, schedule, history),
    );
    ran
}

async fn answer(
    listener: &TcpListener,
    protocol: ProtocolVersion,
    schedule: &ScheduleInfo,
    history: Outcome,
) {
    let (socket, _) = listener.accept().await.unwrap();
    let mut ws = tokio_tungstenite::accept_async(socket).await.unwrap();
    assert!(matches!(receive(&mut ws).await, ClientFrame::Hello(_)));
    let welcome = node(protocol);
    let node_id = welcome.id;
    transmit(
        &mut ws,
        ServerFrame::Welcome(Welcome {
            protocol,
            node: welcome,
        }),
    )
    .await;
    let ClientFrame::Request {
        id,
        call: Call::GetSchedule(read),
    } = receive(&mut ws).await
    else {
        panic!("expected exact schedule inspection");
    };
    assert_eq!(read.schedule, schedule.id);
    transmit(
        &mut ws,
        ServerFrame::Response {
            id,
            outcome: Outcome::Ok(Reply::GetSchedule(schedule.clone())),
        },
    )
    .await;
    let ClientFrame::Request {
        id,
        call: Call::ListRuns(read),
    } = receive(&mut ws).await
    else {
        panic!("expected run history on the inspected connection");
    };
    assert_eq!(read, ListRuns::for_peer(schedule.id, protocol, node_id));
    transmit(
        &mut ws,
        ServerFrame::Response {
            id,
            outcome: history,
        },
    )
    .await;
    if let Some(Ok(message)) = ws.next().await {
        assert!(message.is_close(), "history is a read-only command");
    }
}

fn schedule() -> ScheduleInfo {
    let at = DateTime::UNIX_EPOCH;
    ScheduleInfo {
        id: ScheduleId::random(),
        definition: ScheduleDefinition {
            name: Some("nightly".parse().unwrap()),
            cadence: Cadence::Every {
                seconds: 3600.try_into().unwrap(),
                anchor: Some(at),
            },
            target: ScheduleTarget::Session {
                session: SessionId::random(),
            },
            prompt: "fixture prompt".parse().unwrap(),
            catch_up: CatchUp::Skip,
            max_runs: None,
            ends_at: None,
        },
        state: ScheduleState::Paused { since: at },
        runs: 0,
        last_due: None,
        last_run: None,
        defined_by: Creator::Owner,
        created_at: at,
        updated_at: at,
        revision: 0,
    }
}

fn history() -> Vec<ScheduleRun> {
    let at = DateTime::UNIX_EPOCH;
    let cancelled_at = at.checked_add_signed(TimeDelta::seconds(2)).unwrap();
    let failed_at = at.checked_add_signed(TimeDelta::hours(1)).unwrap();
    let session = SessionId::random();
    let cancelled = ScheduleRun {
        number: RunNumber::FIRST,
        due_at: at,
        at: cancelled_at,
        trigger: RunTrigger::Asked { by: Creator::Owner },
        outcome: RunOutcome::Finished {
            session,
            end: RunEnd::Turn {
                reason: StopReason::Cancelled,
            },
        },
        archive: Some(RunArchive::BackingKept),
        output: None,
    };
    let failed = ScheduleRun {
        number: RunNumber::FIRST.next().unwrap(),
        due_at: failed_at,
        at: failed_at,
        trigger: RunTrigger::Due,
        outcome: RunOutcome::Failed {
            error: RunError::from_wire(&WireError::new(
                ErrorCode::Unavailable,
                "fixture error\nadditional recorded detail",
            )),
            session: None,
        },
        archive: None,
        output: None,
    };
    vec![failed, cancelled]
}

fn node(protocol: ProtocolVersion) -> NodeInfo {
    NodeInfo {
        id: NodeId::random(),
        name: "schedule history fixture".to_owned(),
        hostname: "fixture".to_owned(),
        os: "linux".to_owned(),
        arch: "fixture".to_owned(),
        version: "0.0.0".to_owned(),
        protocol: ProtocolRange {
            max: protocol,
            ..ProtocolRange::CURRENT
        },
        started_at: DateTime::UNIX_EPOCH,
        state: NodeState::Serving,
        public_key: None,
        timezone: None,
    }
}

async fn receive(ws: &mut WebSocketStream<TcpStream>) -> ClientFrame {
    let message = ws.next().await.unwrap().unwrap();
    serde_json::from_str(message.to_text().unwrap()).unwrap()
}

async fn transmit(ws: &mut WebSocketStream<TcpStream>, frame: ServerFrame) {
    let text = serde_json::to_string(&frame).unwrap();
    ws.send(Message::Text(text.into())).await.unwrap();
}
