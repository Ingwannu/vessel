//! The normal run/queue/delete/history path, on a disposable node.

use vessel_proto::automation::{RunNumber, SCHEDULE_RUN_OUTPUT_PROTOCOL};
use vessel_proto::{Call, EventRecord, Mark};
use vessel_store::{RetainedRun, RunReplySpan, Store, StoreConfig, StoreError};

use super::*;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn queued_heartbeat_output_survives_deleting_the_session_and_restarting() {
    within(async {
        let fixture = Fixture::new();
        let node = fixture.start().await;
        let client = fixture.connect(&node).await;
        let session = structured(&client, &fixture).await.id;
        let _started = client.prompt(session, text("wait"), Delivery::Start).await.unwrap();
        let schedule = client.create_schedule(definition(ScheduleTarget::Session { session }, "plain"), true).await.unwrap();
        let run = client.run_schedule(schedule.id).await.unwrap();
        assert!(matches!(run.outcome, RunOutcome::Prompted { delivered: Delivered::Queued { .. }, .. }));
        client.send(session, SessionInput::CancelTurn { turn: None }).await.unwrap();
        let mut stream = client.follow(session, EventSeq::ZERO).await.unwrap();
        let mut seen = Vec::new();
        read_until(&mut stream, &mut seen, |record| matches!(&record.event,
            SessionEvent::Agent { event: AgentEvent::TurnEnded { reason: StopReason::Cancelled, .. } }
        )).await;
        drop(stream);
        let _resumed = client.change_queue(session, QueueChange::Resume).await.unwrap();

        if SCHEDULE_RUN_OUTPUT_PROTOCOL.is_none() {
            let request = vessel_proto::automation::ListRuns { schedule: schedule.id, output_for: Some(client.node().id) };
            let refusal = client.call(request).await;
            assert!(matches!(refusal, Err(vessel_rpc::CallError::UnassignedProtocol { method }) if method == Call::ListRuns(request).method()));
            node.stop().await.unwrap();
            return;
        }
        let wrong_host = vessel_proto::automation::ListRuns { schedule: schedule.id, output_for: Some(vessel_proto::NodeId::random()) };
        assert_eq!(code(client.call(wrong_host).await), ErrorCode::Conflict);
        let reply = received_reply(&client, schedule.id, run.number).await.unwrap();
        assert_eq!(reply, "echo: plain");
        assert!(client.schedule_runs(schedule.id).await.unwrap().iter().all(|run| run.output.is_none()));
        assert!(client.schedule(schedule.id).await.unwrap().last_run.unwrap().output.is_none());
        let marked = client.mark(session, Mark::Archive).await.unwrap();
        assert!(marked.marks.archived_at.is_some());
        assert_eq!(received_reply(&client, schedule.id, run.number).await.unwrap(), "echo: plain");
        delete_ended_target(&client, session).await;
        assert_eq!(code(client.session(session).await), ErrorCode::NotFound);
        node.stop().await.unwrap();

        let node = fixture.start().await;
        let client = fixture.connect(&node).await;
        assert_eq!(received_reply(&client, schedule.id, run.number).await.unwrap(), "echo: plain");
        node.stop().await.unwrap();
    }).await;
}

async fn received_reply(
    client: &NodeClient,
    id: ScheduleId,
    number: RunNumber,
) -> Result<String, vessel_rpc::CallError> {
    step("the attributed output commit", async {
        loop {
            let runs = client.schedule_runs_with_output(id).await?;
            if let Some(output) = runs
                .into_iter()
                .find(|run| run.number == number)
                .and_then(|run| run.output)
            {
                return Ok(output.as_str().to_owned());
            }
            tokio::task::yield_now().await;
        }
    })
    .await
}

/// Identify the actual prompt and successful end in the archived session log.
pub(super) fn archived_turn_span(session: SessionId, seen: &[EventRecord]) -> Option<RunReplySpan> {
    let first = seen
        .iter()
        .find(|record| {
            matches!(
                &record.event,
                SessionEvent::Agent {
                    event: AgentEvent::TurnStarted { .. }
                }
            )
        })?
        .seq;
    let last = seen
        .iter()
        .find(|record| {
            matches!(
                &record.event,
                SessionEvent::Agent {
                    event: AgentEvent::TurnEnded {
                        reason: StopReason::EndTurn,
                        ..
                    }
                }
            )
        })?
        .seq;
    Some(RunReplySpan {
        session,
        first,
        last,
    })
}

/// Read the durable reply after the node has closed its store.
pub(super) async fn archived_reply(
    fixture: &Fixture,
    schedule: ScheduleId,
    number: RunNumber,
) -> Result<(Option<RunReplySpan>, Option<RetainedRun>), StoreError> {
    let store = Store::open(&fixture.data_dir(), StoreConfig::default())
        .await?
        .store;
    let span = store.run_reply_span(schedule, number).await;
    let runs = store.runs_with_output(schedule).await;
    store.close().await;
    Ok((span?, runs?.pop()))
}
