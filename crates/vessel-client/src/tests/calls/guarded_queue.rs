//! A guarded queue removal must keep its guard through every negotiated hop.

use super::{ClientConfig, ErrorCode, NodeClient, ProtocolVersion, ServerFrame, Welcome};
use super::{NonZeroUsize, client_info, node};
use futures_util::{SinkExt as _, StreamExt as _};
use vessel_proto::conversation::{ChangeQueue, GUARDED_QUEUE_REMOVE_PROTOCOL};
use vessel_proto::{Method, PROTOCOL_VERSION, QueueChange, QueueEntryId, SessionId};
use vessel_rpc::CallError;

#[tokio::test]
async fn guarded_queue_removal_does_not_cross_an_old_or_unassigned_hop() {
    assert_no_guarded_removal_frame(Method::ChangeQueue.since().unwrap()).await;
}

#[tokio::test]
async fn guarded_queue_removal_refuses_at_the_immediately_preceding_negotiated_version() {
    // Before assignment, the latest advertised peer must also refuse. After
    // assignment, exercise exactly the last peer that lacks the capability.
    let previous = GUARDED_QUEUE_REMOVE_PROTOCOL.map_or(PROTOCOL_VERSION, |assigned| {
        ProtocolVersion::new(assigned.get().checked_sub(1).unwrap())
    });
    assert_no_guarded_removal_frame(previous).await;
}

async fn assert_no_guarded_removal_frame(old: ProtocolVersion) {
    vessel_testkit::within(std::time::Duration::from_secs(20), check_peer(old))
        .await
        .unwrap();
}

async fn check_peer(old: ProtocolVersion) {
    let (client_end, mut node_end) = vessel_rpc::memory::pair(NonZeroUsize::new(4).unwrap());
    let peer = tokio::spawn(async move {
        let _hello = node_end.next().await.unwrap().unwrap();
        node_end
            .send(
                serde_json::to_string(&ServerFrame::Welcome(Welcome {
                    protocol: old,
                    node: node(),
                }))
                .unwrap(),
            )
            .await
            .unwrap();
        node_end.next().await
    });
    let client = NodeClient::over(client_end, client_info(), &ClientConfig::default())
        .await
        .unwrap();
    assert_eq!(client.protocol(), old);
    let session = SessionId::random();
    let call = ChangeQueue {
        session,
        change: QueueChange::Remove {
            entry: QueueEntryId::random(),
            expected_revision: Some(7),
        },
    };
    let direct = client
        .change_queue(session, call.change.clone())
        .await
        .unwrap_err();
    let forwarded = client.call_on(client.node().id, call).await.unwrap_err();
    assert_blocked(&direct, Method::ChangeQueue, old);
    assert_blocked(&forwarded, Method::Forward, old);
    drop(client);
    assert!(peer.await.unwrap().is_none(), "no removal frame was sent");
}

fn assert_blocked(error: &CallError, method: Method, old: ProtocolVersion) {
    assert_eq!(error.code(), Some(ErrorCode::Unsupported));
    let expected =
        GUARDED_QUEUE_REMOVE_PROTOCOL.map_or(CallError::UnassignedProtocol { method }, |needs| {
            CallError::NotInProtocol {
                method,
                needs,
                negotiated: old,
            }
        });
    assert_eq!(error, &expected);
}
