use futures_util::{SinkExt as _, StreamExt as _};
use tokio::net::{TcpListener, TcpStream};
use tokio_tungstenite::{WebSocketStream, tungstenite::Message};
use vessel_proto::{
    Call, ChoiceValue, ClientFrame, ErrorCode, NodeInfo, OptionCategory, OptionId, OptionKind,
    OptionValue, OptionValueId, Outcome, PROTOCOL_VERSION, Reply, ServerFrame, SessionId,
    SessionOption, Welcome, WireError,
};

use crate::support::{Fixture, within};

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn session_modes_reads_the_exact_session_and_lists_only_advertised_modes() {
    within(async {
        let fixture = Fixture::start().await;
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap().to_string();
        let session = SessionId::random();
        let node = fixture.node().info();
        let peer = tokio::spawn(async move {
            answer_session_options(&listener, &node, session, advertised_options()).await;
            answer_session_options(&listener, &node, session, Vec::new()).await;
        });
        let id = session.to_string();
        let args = ["session", "modes", id.as_str()];
        let listed = fixture.vessel_at(&address, fixture.data(), &args, b"").await;
        assert!(listed.ok, "{}", listed.stderr);
        assert_eq!(
            listed.stdout,
            format!(
                "{session}\nAccess (access)\n  ask  Ask (current) — Confirm changes\n  review  Review\n"
            )
        );

        let empty = fixture.vessel_at(&address, fixture.data(), &args, b"").await;
        assert!(empty.ok, "{}", empty.stderr);
        assert_eq!(empty.stdout, format!("{session}: no selectable modes reported\n"));
        peer.await.unwrap();
        fixture.stop().await;
    })
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn session_mode_sets_only_the_selected_advertised_option_and_checks_the_reply() {
    within(async {
        let fixture = Fixture::start().await;
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap().to_string();
        let session = SessionId::random();
        let node = fixture.node().info();
        let peer = tokio::spawn(async move {
            let before = two_mode_options("ask", "ask");
            answer_session_options(&listener, &node, session, before.clone()).await;
            answer_session_options(&listener, &node, session, before.clone()).await;
            for outcome in [
                Outcome::Ok(Reply::SetSessionOption(two_mode_options("review", "ask"))),
                Outcome::Ok(Reply::SetSessionOption(two_mode_options("ask", "review"))),
                Outcome::Err(WireError::new(
                    ErrorCode::Conflict,
                    "synthetic provider refusal",
                )),
            ] {
                answer_mode_change(&listener, &node, session, before.clone(), outcome).await;
            }
        });
        let id = session.to_string();
        let args = ["session", "mode", id.as_str(), "review"];
        let ambiguous = fixture
            .vessel_at(&address, fixture.data(), &args, b"")
            .await;
        assert!(!ambiguous.ok);
        assert!(ambiguous.stdout.is_empty());
        assert!(ambiguous.stderr.contains("specify --option"));

        let model = [
            "session",
            "mode",
            id.as_str(),
            "review",
            "--option",
            "model",
        ];
        let unrelated = fixture
            .vessel_at(&address, fixture.data(), &model, b"")
            .await;
        assert!(!unrelated.ok);
        assert!(unrelated.stdout.is_empty());
        assert!(unrelated.stderr.contains("not an advertised mode"));

        let exact = [
            "session",
            "mode",
            id.as_str(),
            "review",
            "--option",
            "access",
        ];
        let set = fixture
            .vessel_at(&address, fixture.data(), &exact, b"")
            .await;
        assert!(set.ok, "{}", set.stderr);
        assert_eq!(set.stdout, format!("{session}: access = review\n"));

        let stale = fixture
            .vessel_at(&address, fixture.data(), &exact, b"")
            .await;
        assert!(!stale.ok);
        assert!(stale.stdout.is_empty());
        assert!(stale.stderr.contains("did not confirm the requested mode"));

        let refused = fixture
            .vessel_at(&address, fixture.data(), &exact, b"")
            .await;
        assert!(!refused.ok);
        assert!(refused.stdout.is_empty());
        assert!(refused.stderr.contains("synthetic provider refusal"));
        peer.await.unwrap();
        fixture.stop().await;
    })
    .await;
}

async fn answer_mode_change(
    listener: &TcpListener,
    node: &NodeInfo,
    session: SessionId,
    options: Vec<SessionOption>,
    outcome: Outcome,
) {
    let mut ws = report_session_options(listener, node, session, options).await;
    let ClientFrame::Request {
        id,
        call: Call::SetSessionOption(request),
    } = receive(&mut ws).await
    else {
        panic!("expected a single advertised mode mutation");
    };
    assert_eq!(request.session, session);
    assert_eq!(request.choice.id, OptionId::new("access"));
    assert_eq!(
        request.choice.value,
        ChoiceValue::Select {
            value: OptionValueId::new("review")
        }
    );
    transmit(&mut ws, ServerFrame::Response { id, outcome }).await;
    no_more_calls(&mut ws).await;
}

async fn answer_session_options(
    listener: &TcpListener,
    node: &NodeInfo,
    session: SessionId,
    options: Vec<SessionOption>,
) {
    let mut ws = report_session_options(listener, node, session, options).await;
    no_more_calls(&mut ws).await;
}

async fn report_session_options(
    listener: &TcpListener,
    node: &NodeInfo,
    session: SessionId,
    options: Vec<SessionOption>,
) -> WebSocketStream<TcpStream> {
    let (socket, _address) = listener.accept().await.unwrap();
    let mut ws = tokio_tungstenite::accept_async(socket).await.unwrap();
    assert!(matches!(receive(&mut ws).await, ClientFrame::Hello(_)));
    transmit(
        &mut ws,
        ServerFrame::Welcome(Welcome {
            protocol: PROTOCOL_VERSION,
            node: node.clone(),
        }),
    )
    .await;
    let ClientFrame::Request {
        id,
        call: Call::SessionOptions(request),
    } = receive(&mut ws).await
    else {
        panic!("expected a session.options read");
    };
    assert_eq!(request.session, session);
    transmit(
        &mut ws,
        ServerFrame::Response {
            id,
            outcome: Outcome::Ok(Reply::SessionOptions(options)),
        },
    )
    .await;
    ws
}

async fn no_more_calls(ws: &mut WebSocketStream<TcpStream>) {
    if let Some(Ok(message)) = ws.next().await {
        assert!(message.is_close(), "unexpected additional mode request");
    }
}

fn two_mode_options(access: &str, secondary: &str) -> Vec<SessionOption> {
    let mut options = advertised_options();
    let original = options.last_mut().unwrap();
    let mut other = original.clone();
    other.id = OptionId::new("secondary");
    for (setting, value) in [(original, access), (&mut other, secondary)] {
        let OptionKind::Select { current, .. } = &mut setting.kind else {
            panic!("fixture mode must be selectable");
        };
        *current = OptionValueId::new(value);
    }
    options.push(other);
    options
}

fn advertised_options() -> Vec<SessionOption> {
    let mode = SessionOption {
        id: OptionId::new("access"),
        name: "Access".to_owned(),
        description: None,
        category: OptionCategory::Mode,
        kind: OptionKind::Select {
            current: OptionValueId::new("ask"),
            values: vec![
                OptionValue {
                    id: OptionValueId::new("ask"),
                    name: "Ask".to_owned(),
                    description: Some("Confirm changes".to_owned()),
                    group: None,
                },
                OptionValue {
                    id: OptionValueId::new("review"),
                    name: "Review".to_owned(),
                    description: None,
                    group: None,
                },
            ],
        },
    };
    vec![
        SessionOption {
            id: OptionId::new("model"),
            name: "Model".to_owned(),
            category: OptionCategory::Model,
            ..mode.clone()
        },
        SessionOption {
            id: OptionId::new("extra"),
            name: "Extra".to_owned(),
            kind: OptionKind::Toggle { on: true },
            ..mode.clone()
        },
        mode,
    ]
}

async fn receive(ws: &mut WebSocketStream<TcpStream>) -> ClientFrame {
    let message = ws.next().await.unwrap().unwrap();
    serde_json::from_str(message.to_text().unwrap()).unwrap()
}

async fn transmit(ws: &mut WebSocketStream<TcpStream>, frame: ServerFrame) {
    let text = serde_json::to_string(&frame).unwrap();
    ws.send(Message::Text(text.into())).await.unwrap();
}
