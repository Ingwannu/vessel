use super::{
    Fixture, InboxItem, InboxRead, ListInbox, agent_of, durable, prompt, read_until, within,
};
use vessel_client::NodeClient;
use vessel_proto::inbox_attention::AgentStateBucket;
use vessel_proto::{
    AgentEvent, EventSeq, PermissionOptionId, PermissionOutcome, SessionEvent, SessionId,
    SessionInput, SessionStatus,
};

async fn assert_bucket(client: &NodeClient, id: SessionId, expected: AgentStateBucket) -> EventSeq {
    durable(client, id).await;
    let exact = client.session(id).await.unwrap();
    let listed = client
        .sessions()
        .await
        .unwrap()
        .into_iter()
        .find(|row| row.id == id)
        .unwrap();
    assert_eq!(exact.state_bucket, Some(expected));
    assert_eq!(listed.state_bucket, Some(expected));
    exact.next_seq
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn session_reads_follow_durable_inbox_and_turn_transitions() {
    within(async {
        use AgentStateBucket::{Done, Failed, NeedsInput, Review, Working};

        let fixture = Fixture::new();
        let node = fixture.start().await;
        let owner = fixture.connect(&node).await;
        let session = crate::agents::structured(&owner, &fixture).await.id;
        let mut stream = owner.follow(session, EventSeq::ZERO).await.unwrap();
        let mut seen = Vec::new();
        read_until(&mut stream, &mut seen, |record| {
            matches!(
                record.event,
                SessionEvent::Status {
                    status: SessionStatus::Running
                }
            )
        })
        .await;
        let _ = assert_bucket(&owner, session, Done).await;

        owner.send(session, prompt("tool")).await.unwrap();
        read_until(&mut stream, &mut seen, |record| {
            matches!(agent_of(record), Some(AgentEvent::PermissionRequested(_)))
        })
        .await;
        let _ = assert_bucket(&owner, session, NeedsInput).await;
        let pending = owner
            .inbox(ListInbox::default())
            .await
            .unwrap()
            .entries
            .remove(0);
        let InboxItem::Permission { request, .. } = pending.item else {
            panic!("fixture permission");
        };
        owner
            .mark_inbox(pending.key, InboxRead::Read)
            .await
            .unwrap();
        let _ = assert_bucket(&owner, session, NeedsInput).await;
        owner
            .send(
                session,
                SessionInput::AnswerPermission {
                    id: request.id,
                    outcome: PermissionOutcome::Selected {
                        option: PermissionOptionId::new("allow-once"),
                    },
                },
            )
            .await
            .unwrap();
        read_until(&mut stream, &mut seen, |record| {
            matches!(agent_of(record), Some(AgentEvent::TurnEnded { .. }))
        })
        .await;
        let reviewed = assert_bucket(&owner, session, Review).await;
        owner.read_inbox_through(session, reviewed).await.unwrap();
        let _ = assert_bucket(&owner, session, Done).await;

        owner.send(session, prompt("fail")).await.unwrap();
        read_until(&mut stream, &mut seen, |record| {
            matches!(agent_of(record), Some(AgentEvent::TurnFailed { .. }))
        })
        .await;
        let failed = assert_bucket(&owner, session, Failed).await;
        owner.read_inbox_through(session, failed).await.unwrap();
        let _ = assert_bucket(&owner, session, Failed).await;

        owner.send(session, prompt("wait")).await.unwrap();
        read_until(&mut stream, &mut seen, |record| {
            matches!(agent_of(record), Some(AgentEvent::TurnStarted { .. }))
        })
        .await;
        let _ = assert_bucket(&owner, session, Working).await;
        node.stop().await.unwrap();
    })
    .await;
}
