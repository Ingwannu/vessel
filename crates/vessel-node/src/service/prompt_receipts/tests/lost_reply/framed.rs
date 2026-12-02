//! The SDK talks to the guarded server through two bounded frame lanes.
//! The proxy discards only the accepted reply for the submitted request.

use futures_util::{SinkExt as _, StreamExt as _};
use tokio::task::JoinHandle;
use vessel_client::CallError;
use vessel_proto::{
    Call, ClientFrame, Hello, Outcome, PROTOCOL_VERSION, ProtocolRange, ProtocolVersion, Reply,
    Request as _, RequestId, ServerFrame,
    timeline::{PromptReceipt, SubmitPromptReply},
};

use super::*;

type Endpoint = (
    memory::MemoryTransport,
    oneshot::Receiver<Connection>,
    JoinHandle<()>,
);

fn serve(node: &Node, device: DeviceId) -> Endpoint {
    let gateway = &node.secure;
    let server = Server::new(
        Arc::clone(&gateway.service),
        gateway.lifecycle.watch_info(),
        gateway.config.clone(),
        CancellationToken::new(),
    );
    let (wire, node_end) = memory::pair(NonZeroUsize::new(16).unwrap());
    let (admitted, caller) = oneshot::channel();
    let serving = tokio::spawn(async move {
        server
            .serve(node_end, |peer| {
                let principal = Principal::Device {
                    id: device,
                    scopes: vec![Scope::Read, Scope::Operate],
                };
                let connection = Connection::new(peer, principal.clone());
                drop(admitted.send(connection.acting_as(principal)));
                connection
            })
            .await
            .unwrap();
    });
    (wire, caller, serving)
}

fn client_info() -> ClientInfo {
    ClientInfo {
        name: "prompt-receipt-fixture".to_owned(),
        version: "0".to_owned(),
    }
}

async fn client(wire: memory::MemoryTransport) -> NodeClient {
    NodeClient::over(wire, client_info(), &ClientConfig::default())
        .await
        .unwrap()
}

pub(super) async fn normal(
    node: &Node,
    device: DeviceId,
) -> (NodeClient, Connection, JoinHandle<()>) {
    let (wire, caller, serving) = serve(node, device);
    let client = client(wire).await;
    (client, caller.await.unwrap(), serving)
}

pub(super) struct Lost {
    accepted: oneshot::Receiver<PromptReceipt>,
    discard: oneshot::Sender<()>,
    submit: JoinHandle<Result<SubmitPromptReply, CallError>>,
    transport: JoinHandle<()>,
    serving: JoinHandle<()>,
}

impl Lost {
    pub(super) async fn drop_response(self) -> (PromptReceipt, CallError) {
        let accepted = self.accepted.await.unwrap();
        self.discard.send(()).unwrap();
        let error = self.submit.await.unwrap().unwrap_err();
        self.transport.await.unwrap();
        self.serving.await.unwrap();
        (accepted, error)
    }
}

pub(super) async fn drop_submit_reply(
    node: &Node,
    device: DeviceId,
    request: SubmitPrompt,
) -> Lost {
    let (node_end, _caller, serving) = serve(node, device);
    let (client_end, relay) = memory::pair(NonZeroUsize::new(16).unwrap());
    let (accepted, result) = oneshot::channel();
    let (discard, closed) = oneshot::channel();
    let transport = tokio::spawn(relay_and_drop(node_end, relay, accepted, closed));
    let client = client(client_end).await;
    let submit = tokio::spawn(async move { client.call(request).await });
    Lost {
        accepted: result,
        discard,
        submit,
        transport,
        serving,
    }
}

async fn relay_and_drop(
    mut node: memory::MemoryTransport,
    mut client: memory::MemoryTransport,
    accepted: oneshot::Sender<PromptReceipt>,
    discard: oneshot::Receiver<()>,
) {
    let mut request_id = None;
    loop {
        tokio::select! {
            incoming = client.next() => {
                let frame = incoming.unwrap().unwrap();
                if let ClientFrame::Request { id, call: Call::SubmitPrompt(_) } =
                    serde_json::from_str(&frame).unwrap()
                {
                    assert!(request_id.replace(id).is_none());
                }
                node.send(frame).await.unwrap();
            }
            incoming = node.next() => {
                let frame = incoming.unwrap().unwrap();
                if let ServerFrame::Response {
                    id, outcome: Outcome::Ok(Reply::SubmitPrompt(SubmitPromptReply::Accepted { receipt })),
                } = serde_json::from_str(&frame).unwrap()
                {
                    assert_eq!(request_id, Some(id));
                    accepted.send(receipt).unwrap();
                    discard.await.unwrap();
                    return;
                }
                client.send(frame).await.unwrap();
            }
        }
    }
}

pub(super) async fn refuse_on_prior_peer(node: &Node, device: DeviceId, request: &SubmitPrompt) {
    let version = PROMPT_RECEIPT_PROTOCOL.map_or(PROTOCOL_VERSION, |floor| {
        ProtocolVersion::new(floor.get().checked_sub(1).unwrap())
    });
    let observe = ObservePromptReceipt {
        request: request.clone(),
    };
    refuse_calls(
        node,
        device,
        version,
        [request.clone().into_call(), observe.into_call()],
    )
    .await;
}

pub(super) async fn refuse_calls<const N: usize>(
    node: &Node,
    device: DeviceId,
    version: ProtocolVersion,
    calls: [Call; N],
) {
    let (mut wire, _caller, serving) = serve(node, device);
    let hello = ClientFrame::Hello(Hello {
        protocol: ProtocolRange {
            min: version,
            max: version,
        },
        client: client_info(),
    });
    let ServerFrame::Welcome(welcome) = exchange(&mut wire, hello).await else {
        panic!("expected the preceding peer to negotiate normally")
    };
    assert_eq!(welcome.protocol, version);
    for (id, call) in (1..).zip(calls) {
        let id = RequestId::new(id);
        let frame = exchange(&mut wire, ClientFrame::Request { id, call }).await;
        let ServerFrame::Response {
            id: returned,
            outcome: Outcome::Err(error),
        } = frame
        else {
            panic!("prior negotiation must refuse the opted-in call")
        };
        assert_eq!(returned, id);
        assert_eq!(error.code, ErrorCode::Unsupported);
    }
    drop(wire);
    serving.await.unwrap();
}

async fn exchange(wire: &mut memory::MemoryTransport, frame: ClientFrame) -> ServerFrame {
    wire.send(serde_json::to_string(&frame).unwrap())
        .await
        .unwrap();
    serde_json::from_str(&wire.next().await.unwrap().unwrap()).unwrap()
}
