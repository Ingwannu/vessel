//! Starting a conversation with the normal run command sends one prompt.

use futures_util::{SinkExt as _, StreamExt as _};
use tokio::net::{TcpListener, TcpStream};
use tokio_tungstenite::{WebSocketStream, tungstenite::Message};
use vessel_proto::{
    AgentEvent, Call, ClientFrame, ContentBlock, ErrorCode, EventSeq, NodeInfo, Outcome,
    PROTOCOL_VERSION, Reply, ServerFrame, SessionEvent, SessionId, SessionInfo, SessionInput,
    SessionMode, Welcome, WireError,
};

use crate::support::{Fixture, within};

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn run_with_an_initial_prompt_starts_a_structured_turn() {
    within(async {
        let fixture = Fixture::start().await;
        let rejected = fixture
            .vessel(&["run", "claude", "--prompt", "plain"], b"")
            .await;
        assert!(!rejected.ok);
        assert!(
            rejected
                .stderr
                .contains("--prompt requires a structured session")
        );
        let owner = fixture.owner().await;
        assert!(owner.sessions().await.unwrap().is_empty());

        let opened = fixture
            .vessel(
                &[
                    "run",
                    "claude",
                    "--structured",
                    "--detach",
                    "--cwd",
                    &fixture.cwd(),
                    "--prompt",
                    "plain",
                ],
                b"",
            )
            .await;
        assert!(opened.ok, "{}", opened.stderr);
        let id: SessionId = opened.stdout.trim().parse().unwrap();
        let mut log = owner.follow(id, EventSeq::ZERO).await.unwrap();
        let mut prompts = Vec::new();
        loop {
            let event = log
                .next()
                .await
                .expect("the turn must end before the stream")
                .unwrap()
                .event;
            if let SessionEvent::Agent {
                event: AgentEvent::TurnStarted { content },
            } = event
            {
                prompts.push(content);
            } else if matches!(
                event,
                SessionEvent::Agent {
                    event: AgentEvent::TurnEnded { .. }
                }
            ) {
                break;
            }
        }
        assert_eq!(
            prompts,
            [vec![ContentBlock::Text {
                text: "plain".to_owned()
            }]]
        );
        let sessions = owner.sessions().await.unwrap();
        assert_eq!(sessions.len(), 1);
        assert_eq!(sessions[0].id, id);
        let page = owner.read(id, EventSeq::ZERO, 128).await.unwrap();
        assert!(page.at_end);
        assert_eq!(
            page.records
                .iter()
                .filter(|row| matches!(
                    row.event,
                    SessionEvent::Agent {
                        event: AgentEvent::TurnStarted { .. }
                    }
                ))
                .count(),
            1
        );
        fixture.stop().await;
    })
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn run_reports_confirmed_session_when_one_initial_delivery_is_refused() {
    within(async {
        let fixture = Fixture::start().await;
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap().to_string();
        let id = SessionId::random();
        let peer = tokio::spawn(refuse_initial_prompt(listener, fixture.node().info(), id));
        let ran = fixture
            .vessel_at(
                &address,
                fixture.data(),
                &[
                    "run",
                    "claude",
                    "--structured",
                    "--detach",
                    "--prompt",
                    "plain",
                ],
                b"",
            )
            .await;
        peer.await.unwrap();
        assert!(!ran.ok);
        assert!(ran.stdout.is_empty());
        assert!(ran.stderr.contains(&format!(
            "session {id} was created but initial prompt delivery was not confirmed"
        )));
        assert!(ran.stderr.contains("synthetic initial input conflict"));
        fixture.stop().await;
    })
    .await;
}

async fn refuse_initial_prompt(listener: TcpListener, node: NodeInfo, session: SessionId) {
    let (socket, _address) = listener.accept().await.unwrap();
    let mut ws = tokio_tungstenite::accept_async(socket).await.unwrap();
    assert!(matches!(receive(&mut ws).await, ClientFrame::Hello(_)));
    transmit(
        &mut ws,
        ServerFrame::Welcome(Welcome {
            protocol: PROTOCOL_VERSION,
            node,
        }),
    )
    .await;
    let ClientFrame::Request {
        id,
        call: Call::CreateSession(create),
    } = receive(&mut ws).await
    else {
        panic!("expected a structured session creation");
    };
    assert!(matches!(&create.spec.mode, SessionMode::Structured { .. }));
    let opened = SessionInfo::new(session, create.spec, chrono::DateTime::UNIX_EPOCH);
    transmit(
        &mut ws,
        ServerFrame::Response {
            id,
            outcome: Outcome::Ok(Reply::CreateSession(opened)),
        },
    )
    .await;

    let ClientFrame::Request {
        id,
        call: Call::SendInput(send),
    } = receive(&mut ws).await
    else {
        panic!("expected one ordinary structured input");
    };
    assert_eq!(send.session, session);
    assert_eq!(
        send.input,
        SessionInput::Prompt {
            content: vec![ContentBlock::Text {
                text: "plain".to_owned()
            }],
        }
    );
    transmit(
        &mut ws,
        ServerFrame::Response {
            id,
            outcome: Outcome::Err(WireError::new(
                ErrorCode::Conflict,
                "synthetic initial input conflict",
            )),
        },
    )
    .await;
    if let Some(Ok(message)) = ws.next().await {
        assert!(message.is_close(), "unexpected retry after the refusal");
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
