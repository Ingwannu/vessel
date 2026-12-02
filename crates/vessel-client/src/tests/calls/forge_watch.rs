//! An older peer must not receive any Background work request.

use super::{ClientConfig, NodeClient, NonZeroUsize, ProtocolVersion, ServerFrame, Welcome};
use super::{client_info, node};
use futures_util::{SinkExt as _, StreamExt as _};
use vessel_proto::{
    Call, ChangeWatchId, SessionId,
    forge::{
        ForgeUrl, ListBackgroundWork, StartChangeWatch, StopBackgroundWork, StopOwnChangeWatch,
    },
};
use vessel_rpc::{CallError, UnaryCall};

#[tokio::test]
async fn change_watch_methods_refuse_protocol_56_before_sending_a_frame() {
    vessel_testkit::within(std::time::Duration::from_secs(20), check_peer())
        .await
        .unwrap();
}

async fn check_peer() {
    let negotiated = ProtocolVersion::new(56);
    let (client_end, mut node_end) = vessel_rpc::memory::pair(NonZeroUsize::new(4).unwrap());
    let peer = tokio::spawn(async move {
        let _hello = node_end.next().await.unwrap().unwrap();
        node_end
            .send(
                serde_json::to_string(&ServerFrame::Welcome(Welcome {
                    protocol: negotiated,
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
    assert_eq!(client.protocol(), negotiated);
    for call in calls() {
        let method = call.method();
        let error = client
            .call_any(UnaryCall::try_from(call).unwrap())
            .await
            .unwrap_err();
        assert_eq!(
            error,
            CallError::NotInProtocol {
                method,
                needs: ProtocolVersion::new(57),
                negotiated,
            }
        );
    }
    drop(client);
    assert!(peer.await.unwrap().is_none(), "no watch call was sent");
}

fn calls() -> [Call; 4] {
    let url: ForgeUrl = "https://github.com/fixture/project/pull/1".parse().unwrap();
    let session = SessionId::random();
    [
        Call::StartChangeWatch(StartChangeWatch { url: url.clone() }),
        Call::StopOwnChangeWatch(StopOwnChangeWatch { url }),
        Call::ListBackgroundWork(ListBackgroundWork {
            session,
            known: None,
        }),
        Call::StopBackgroundWork(StopBackgroundWork {
            session,
            watch: ChangeWatchId::random(),
        }),
    ]
}
