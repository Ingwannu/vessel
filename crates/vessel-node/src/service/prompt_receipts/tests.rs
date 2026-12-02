use std::{num::NonZeroUsize, path::PathBuf, sync::Arc, time::Duration};

use tokio::sync::oneshot;
use tokio_util::sync::CancellationToken;
use vessel_client::NodeClient;
use vessel_harness::{HarnessEnv, Lookup};
use vessel_proto::timeline::{
    ClientMessageId, PROMPT_RECEIPT_PROTOCOL, PromptDisposition, PromptReceiptBinding,
    SubmissionAcceptedKind, SubmissionDelivery, SubmitPrompt,
};
use vessel_proto::{
    ClientInfo, ContentBlock, Creator, DeviceId, ErrorCode, Handler as _, HarnessKind, Scope,
    SessionId, SessionInfo, SessionMode, SessionSpec,
};
use vessel_rpc::{ClientConfig, Server, memory};
use vessel_store::{DataDir, ReceiptAdmission};

use super::*;
use crate::{Config, Node, principal::Principal};

mod lost_reply;

#[tokio::test]
async fn authenticated_observation_reads_only_the_original_creator_session_and_payload() {
    vessel_testkit::within(Duration::from_secs(20), Box::pin(check_original_lookup()))
        .await
        .unwrap();
}

async fn check_original_lookup() {
    let temp = tempfile::tempdir().unwrap();
    let mut config = Config::new(
        DataDir::new(temp.path().join("data")),
        HarnessEnv::new(temp.path().join("home")),
    );
    config.bind = None;
    config.harness_lookup = Lookup::new(Vec::<PathBuf>::new());
    let node = Node::start(config).await.unwrap();
    let gateway = &node.secure;
    let guarded = &gateway.service;
    let store = guarded.0.sessions.store();
    let original = SessionId::random();
    let sibling = SessionId::random();
    for id in [original, sibling] {
        let spec = SessionSpec::new(
            HarnessKind::Codex,
            SessionMode::Structured {
                model: None,
                resume: None,
                options: Vec::new(),
            },
        );
        store
            .create_session(SessionInfo::new(id, spec, chrono::Utc::now()))
            .await
            .unwrap();
    }

    let device = DeviceId::random();
    let by = Creator::Device { id: device };
    let request = ObservePromptReceipt {
        request: SubmitPrompt {
            session: original,
            message: ClientMessageId::random(),
            content: vec![ContentBlock::Text {
                text: "synthetic original".to_owned(),
            }],
            delivery: SubmissionDelivery::Start,
            native_command: None,
        },
    };
    let (caller, client, serving) = connect(&node, device).await;
    let message = &request.request.message;
    assert!(matches!(
        guarded.observe_prompt_receipt(&caller, request.clone()).await.unwrap(),
        ObservePromptReceiptReply::Unobserved { message: missing } if &missing == message
    ));
    let ReceiptAdmission::New(token) = store
        .admit_prompt(request.request.clone(), by)
        .await
        .unwrap()
    else {
        panic!("the read did not reserve this key");
    };
    assert!(matches!(
        guarded.observe_prompt_receipt(&caller, request.clone()).await.unwrap(),
        ObservePromptReceiptReply::OutcomeUnknown { message: pending } if &pending == message
    ));
    let receipt = store
        .accept_prompt(
            token,
            SubmissionAcceptedKind::Prompt {
                disposition: PromptDisposition::Started,
            },
        )
        .await
        .unwrap();
    let accepted = ObservePromptReceiptReply::Accepted {
        receipt,
        binding: PromptReceiptBinding::Unobserved,
    };
    assert_eq!(
        guarded
            .observe_prompt_receipt(&caller, request.clone())
            .await
            .unwrap(),
        accepted
    );
    if PROMPT_RECEIPT_PROTOCOL.is_some() {
        assert_eq!(client.call(request.clone()).await.unwrap(), accepted);
    }

    assert_other_identities(guarded, &caller, request, sibling).await;
    drop((caller, client));
    serving.await.unwrap();
    node.stop().await.unwrap();
}

async fn connect(
    node: &Node,
    device: DeviceId,
) -> (Connection, NodeClient, tokio::task::JoinHandle<()>) {
    let gateway = &node.secure;
    let server = Server::new(
        Arc::clone(&gateway.service),
        gateway.lifecycle.watch_info(),
        gateway.config.clone(),
        CancellationToken::new(),
    );
    let (client_end, node_end) = memory::pair(NonZeroUsize::new(8).unwrap());
    let (admitted, receive) = oneshot::channel();
    let serving = tokio::spawn(async move {
        server
            .serve(node_end, move |peer| {
                let connection = Connection::new(peer, reader(device));
                drop(admitted.send(connection.acting_as(reader(device))));
                connection
            })
            .await
            .unwrap();
    });
    let client = NodeClient::over(
        client_end,
        ClientInfo {
            name: "receipt-fixture".to_owned(),
            version: "0".to_owned(),
        },
        &ClientConfig::default(),
    )
    .await
    .unwrap();
    let caller = receive.await.unwrap();
    (caller, client, serving)
}

async fn assert_other_identities(
    guarded: &crate::guard::Guarded,
    caller: &Connection,
    request: ObservePromptReceipt,
    sibling: SessionId,
) {
    let outsider = caller.acting_as(reader(DeviceId::random()));
    assert!(matches!(
        guarded
            .observe_prompt_receipt(&outsider, request.clone())
            .await
            .unwrap(),
        ObservePromptReceiptReply::KeyConflict { .. }
    ));
    let mut changed = request.clone();
    changed.request.content.clear();
    assert!(matches!(
        guarded
            .observe_prompt_receipt(caller, changed)
            .await
            .unwrap(),
        ObservePromptReceiptReply::KeyConflict { .. }
    ));
    let mut wrong_session = request;
    wrong_session.request.session = sibling;
    assert!(matches!(
        guarded
            .observe_prompt_receipt(caller, wrong_session.clone())
            .await
            .unwrap(),
        ObservePromptReceiptReply::Unobserved { .. }
    ));
    wrong_session.request.session = SessionId::random();
    assert_eq!(
        guarded
            .observe_prompt_receipt(caller, wrong_session)
            .await
            .unwrap_err()
            .code,
        ErrorCode::NotFound
    );
}

fn reader(device: DeviceId) -> Principal {
    Principal::Device {
        id: device,
        scopes: vec![Scope::Read],
    }
}
