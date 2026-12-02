//! A raw peer exercises server admission independently of the typed client check.

use std::{num::NonZeroUsize, sync::Arc};

use futures_util::{SinkExt as _, StreamExt as _};
use tokio_util::sync::CancellationToken;
use vessel_client::CallError;
use vessel_proto::registry::{
    GetWorkspace, RestoreWorkspace, WORKSPACE_RESTORE_PROTOCOL, WorkspaceDescriptor,
};
use vessel_proto::{
    ClientFrame, ClientInfo, ErrorCode, Hello, Method, Outcome, PROTOCOL_VERSION, ProtocolRange,
    ProtocolVersion, Reply, Request as _, RequestId, ServerFrame,
};
use vessel_rpc::{Server, memory};

use super::{Connection, Node, assert_record_and_sentinel};

pub(super) async fn refuses_before_dispatch(
    node: &Node,
    request: &RestoreWorkspace,
    archived: &WorkspaceDescriptor,
) {
    // When staged, also exercise raw unassigned admission. The activation
    // branch requires the immediately preceding version, even after later bumps.
    let assigned = WORKSPACE_RESTORE_PROTOCOL;
    let offered = assigned.map_or(PROTOCOL_VERSION, |version| {
        ProtocolVersion::new(version.get().checked_sub(1).unwrap())
    });
    let gateway = &node.secure;
    let server = Server::new(
        Arc::clone(&gateway.service),
        gateway.lifecycle.watch_info(),
        gateway.config.clone(),
        CancellationToken::new(),
    );
    let (mut peer, node_end) = memory::pair(NonZeroUsize::new(16).unwrap());
    let serving = tokio::spawn(async move { server.serve(node_end, Connection::owner).await });
    greet(&mut peer, offered, request.node).await;
    assert_refused(&mut peer, offered, request, assigned).await;

    // The same negotiated connection can still inspect the exact archive.
    let id = RequestId::new(2);
    let frame = exchange(
        &mut peer,
        ClientFrame::Request {
            id,
            call: GetWorkspace {
                workspace: request.workspace,
                changed_from: None,
            }
            .into_call(),
        },
    )
    .await;
    let ServerFrame::Response {
        id: returned,
        outcome: Outcome::Ok(Reply::GetWorkspace(inspection)),
    } = frame
    else {
        panic!("expected workspace inspection, got {frame:?}");
    };
    assert_eq!(returned, id);
    assert_eq!(inspection.workspace, *archived);
    assert_record_and_sentinel(&gateway.service.0, archived).await;
    drop(peer);
    serving.await.unwrap().unwrap();
}

async fn greet(
    peer: &mut memory::MemoryTransport,
    version: ProtocolVersion,
    node: vessel_proto::NodeId,
) {
    let frame = exchange(
        peer,
        ClientFrame::Hello(Hello {
            protocol: ProtocolRange {
                min: version,
                max: version,
            },
            client: ClientInfo {
                name: "preceding-restore-fixture".to_owned(),
                version: "0".to_owned(),
            },
        }),
    )
    .await;
    let ServerFrame::Welcome(welcome) = frame else {
        panic!("expected a welcome, got {frame:?}");
    };
    assert_eq!(welcome.protocol, version);
    assert_eq!(welcome.node.id, node);
}

async fn assert_refused(
    peer: &mut memory::MemoryTransport,
    offered: ProtocolVersion,
    request: &RestoreWorkspace,
    assigned: Option<ProtocolVersion>,
) {
    let id = RequestId::new(1);
    let refused = exchange(
        peer,
        ClientFrame::Request {
            id,
            call: request.clone().into_call(),
        },
    )
    .await;
    let ServerFrame::Response {
        id: returned,
        outcome: Outcome::Err(error),
    } = refused
    else {
        panic!("an older connection must not reach restore, got {refused:?}");
    };
    assert_eq!(returned, id);
    assert_eq!(error.code, ErrorCode::Unsupported);
    let method = Method::RestoreWorkspace;
    let expected = assigned.map_or_else(
        || CallError::UnassignedProtocol { method }.to_string(),
        |needs| {
            format!(
                "`{}` as sent needs protocol {needs}; this connection speaks {offered}",
                method.as_str()
            )
        },
    );
    assert_eq!(error.message, expected);
}

async fn exchange(peer: &mut memory::MemoryTransport, request: ClientFrame) -> ServerFrame {
    peer.send(serde_json::to_string(&request).unwrap())
        .await
        .unwrap();
    serde_json::from_str(&peer.next().await.unwrap().unwrap()).unwrap()
}
