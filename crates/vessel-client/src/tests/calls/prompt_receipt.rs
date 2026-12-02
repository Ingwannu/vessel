//! A reconnect must not ship a recovery request to an incompatible peer.

use super::{ClientConfig, NodeClient, ProtocolVersion, ServerFrame, Welcome};
use super::{NonZeroUsize, client_info, node};
use futures_util::{SinkExt as _, StreamExt as _};
use vessel_proto::{
    ContentBlock, Method, PROTOCOL_VERSION, SessionId,
    timeline::{
        ClientMessageId, ObservePromptReceipt, PROMPT_RECEIPT_PROTOCOL, SubmissionDelivery,
        SubmitPrompt,
    },
};
use vessel_rpc::CallError;

#[tokio::test]
async fn prompt_receipt_calls_refuse_before_the_negotiated_floor_without_a_frame() {
    vessel_testkit::within(std::time::Duration::from_secs(20), check_peer())
        .await
        .unwrap();
}

async fn check_peer() {
    let protocol = PROMPT_RECEIPT_PROTOCOL.map_or(PROTOCOL_VERSION, |floor| {
        ProtocolVersion::new(floor.get().checked_sub(1).unwrap())
    });
    let (client_end, mut node_end) = vessel_rpc::memory::pair(NonZeroUsize::new(4).unwrap());
    let peer = tokio::spawn(async move {
        let _hello = node_end.next().await.unwrap().unwrap();
        node_end
            .send(
                serde_json::to_string(&ServerFrame::Welcome(Welcome {
                    protocol,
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
    assert_eq!(client.protocol(), protocol);
    let request = SubmitPrompt {
        session: SessionId::random(),
        message: ClientMessageId::random(),
        content: vec![ContentBlock::Text {
            text: "synthetic prompt".to_owned(),
        }],
        delivery: SubmissionDelivery::Start,
        native_command: None,
    };
    let submit = client.call(request.clone()).await.unwrap_err();
    let observe = client
        .call(ObservePromptReceipt { request })
        .await
        .unwrap_err();
    for (error, method) in [
        (submit, Method::SubmitPrompt),
        (observe, Method::ObservePromptReceipt),
    ] {
        let expected =
            PROMPT_RECEIPT_PROTOCOL.map_or(CallError::UnassignedProtocol { method }, |needs| {
                CallError::NotInProtocol {
                    method,
                    needs,
                    negotiated: protocol,
                }
            });
        assert_eq!(error, expected);
    }
    drop(client);
    assert!(peer.await.unwrap().is_none(), "no receipt call was sent");
}
