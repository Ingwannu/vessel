//! The same node and authenticated device recover a lost committed reply.

use std::{path::Path, time::Duration};

use futures_util::FutureExt as _;
use tempfile::TempDir;
use tokio::{
    io::{AsyncReadExt as _, AsyncWriteExt as _},
    net::{TcpListener, TcpStream},
};
use vessel_harness::fakes::{Role, install};
use vessel_proto::{
    AgentEvent, EventSeq, SessionEvent, SessionStatus, WorkspaceId,
    registry::{
        CreateWorkspaceSession, OpenProjectWorkspace, WORKSPACE_SESSION_PROTOCOL,
        WorkspaceAutomation, WorkspaceIsolation, WorkspaceVisibility,
    },
};
use vessel_store::WorkspaceProvision;
use vessel_testkit::Fake;

use super::*;

mod framed;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn lost_workspace_prompt_reply_recovers_one_durable_turn_and_one_provider_dispatch() {
    vessel_testkit::within(Duration::from_secs(45), Box::pin(exercise()))
        .await
        .unwrap();
}

async fn exercise() {
    let fixture = Fixture::new().await;
    let node = fixture.start().await;
    let device = DeviceId::random();
    let (client, context, serving) = framed::normal(&node, device).await;
    let request = fixture.workspace_start(&node, device).await;
    let vessel_proto::workspace::WorkspaceRoot::Project { project } = request.root else {
        panic!("the synthetic workspace uses its registered project root")
    };
    refuse_workspace_actions_on_old_peer(&node, device, &fixture, &request).await;
    let session = if WORKSPACE_SESSION_PROTOCOL.is_some() {
        client.call(request).await.unwrap()
    } else {
        // The same registered-session handler is exercised on staged trees.
        node.secure
            .service
            .create_workspace_session(&context, request)
            .await
            .unwrap()
    };
    assert_eq!(
        session.spec.place.as_deref(),
        Some(&vessel_proto::workspace::SessionPlace::Project { project, dir: None })
    );
    let session = session.id;
    ready(&client, session).await;
    let request = original_prompt(session);
    framed::refuse_on_prior_peer(&node, device, &request).await;
    let (discarded, gate) =
        forget_accepted_reply(&node, device, &fixture, &context, &request).await;
    drop((client, context));
    serving.await.unwrap();

    let (reopened, current, serving) = framed::normal(&node, device).await;
    assert_eq!(
        reopened.node().id,
        node.secure.lifecycle.watch_info().borrow().id
    );
    let mut progress = reopened.follow(session, EventSeq::ZERO).await.unwrap();
    let observed_turn = observe_binding(&node, &reopened, &current, &request, &discarded).await;
    release_provider(gate).await;
    let ended = loop {
        let record = progress.next().await.unwrap().unwrap();
        if matches!(
            record.event,
            SessionEvent::Agent {
                event: AgentEvent::TurnEnded { .. }
            }
        ) {
            break record.seq;
        }
    };
    drop(progress);
    assert_replay_and_conflict(&node, &reopened, &current, &request, discarded).await;
    assert_one_provider_turn(&node, session, observed_turn, ended).await;
    drop((reopened, current));
    serving.await.unwrap();
    node.stop().await.unwrap();
    assert!(
        fixture.provider.accept().now_or_never().is_none(),
        "no second synthetic provider gate arrived"
    );
}

async fn refuse_workspace_actions_on_old_peer(
    node: &Node,
    device: DeviceId,
    fixture: &Fixture,
    request: &CreateWorkspaceSession,
) {
    use vessel_proto::{Request as _, workspace::AddProject};
    let path = fixture.root().join("project");
    let open = OpenProjectWorkspace {
        node: request.node,
        path: path.clone(),
    };
    let add = AddProject {
        path,
        name: None,
        exact_node: Some(request.node),
    };
    framed::refuse_calls(
        node,
        device,
        vessel_proto::ProtocolVersion::new(53),
        [
            open.into_call(),
            add.into_call(),
            request.clone().into_call(),
        ],
    )
    .await;
}

async fn forget_accepted_reply(
    node: &Node,
    device: DeviceId,
    fixture: &Fixture,
    context: &Connection,
    request: &SubmitPrompt,
) -> (vessel_proto::timeline::PromptReceipt, TcpStream) {
    if PROMPT_RECEIPT_PROTOCOL.is_some() {
        let with_loss = framed::drop_submit_reply(node, device, request.clone()).await;
        let gate = fixture.provider_arrived().await;
        let (discarded, failure) = with_loss.drop_response().await;
        assert_eq!(failure, vessel_client::CallError::Disconnected);
        return (discarded, gate);
    }
    // Before allocation, run the very same guarded writer and real fake.
    // The positive framed leg above is required on the assigned tree.
    let (reply, gate) = tokio::join!(
        node.secure.service.submit_prompt(context, request.clone()),
        fixture.provider_arrived(),
    );
    let SubmitPromptReply::Accepted { receipt } = reply.unwrap() else {
        panic!("the registered session did not commit its original send")
    };
    (receipt, gate)
}

async fn observe_binding(
    node: &Node,
    client: &NodeClient,
    context: &Connection,
    request: &SubmitPrompt,
    discarded: &vessel_proto::timeline::PromptReceipt,
) -> EventSeq {
    let observe = ObservePromptReceipt {
        request: request.clone(),
    };
    let observed = if PROMPT_RECEIPT_PROTOCOL.is_some() {
        client.call(observe).await.unwrap()
    } else {
        node.secure
            .service
            .observe_prompt_receipt(context, observe)
            .await
            .unwrap()
    };
    let ObservePromptReceiptReply::Accepted {
        receipt,
        binding: PromptReceiptBinding::Turn { started },
    } = observed
    else {
        panic!("reopening must recover the original immutable turn binding")
    };
    assert_eq!(&receipt, discarded);
    assert_eq!(receipt.message, request.message);
    started
}

async fn assert_replay_and_conflict(
    node: &Node,
    client: &NodeClient,
    context: &Connection,
    request: &SubmitPrompt,
    receipt: vessel_proto::timeline::PromptReceipt,
) {
    use vessel_proto::timeline::SubmitPromptReply;
    let mut changed = request.clone();
    changed.content = vec![ContentBlock::Text {
        text: "another synthetic input".to_owned(),
    }];
    // These explicit protocol checks do not give the recovered app a resend
    // path. They exercise collision handling after the original reply is lost.
    let expected_replay = SubmitPromptReply::Accepted { receipt };
    let expected_conflict = SubmitPromptReply::KeyConflict {
        message: request.message.clone(),
    };
    for (submit, expected) in [
        (request.clone(), expected_replay),
        (changed, expected_conflict),
    ] {
        let actual = if PROMPT_RECEIPT_PROTOCOL.is_some() {
            client.call(submit).await.unwrap()
        } else {
            node.secure
                .service
                .submit_prompt(context, submit)
                .await
                .unwrap()
        };
        assert_eq!(actual, expected);
    }
}

async fn assert_one_provider_turn(
    node: &Node,
    session: SessionId,
    started: EventSeq,
    ended: EventSeq,
) {
    let sessions = &node.secure.service.0.sessions;
    let crate::sessions::Found::Live {
        handle,
        mut durability,
    } = sessions.find(session).await.unwrap()
    else {
        panic!("the fake remains live after completing its turn")
    };
    let through = handle.info().next_seq.max(ended.next().unwrap());
    crate::persist::wait_until(session, &mut durability, through)
        .await
        .unwrap();
    let log = sessions
        .store()
        .read_events(session, EventSeq::ZERO, 128)
        .await
        .unwrap();
    let original = original_prompt(session).content;
    let turns: Vec<_> = log
        .records
        .iter()
        .filter_map(|record| {
            if let SessionEvent::Agent {
                event: AgentEvent::TurnStarted { content },
            } = &record.event
            {
                assert_eq!(content, &original);
                Some(record.seq)
            } else {
                None
            }
        })
        .collect();
    assert_eq!(turns, vec![started], "one retained original prompt turn");
    let replies = log
        .records
        .iter()
        .filter_map(|record| {
            if let SessionEvent::Agent {
                event:
                    AgentEvent::MessageChunk {
                        content: ContentBlock::Text { text },
                    },
            } = &record.event
                && text.starts_with("echo:")
            {
                Some(text.as_str())
            } else {
                None
            }
        })
        .collect::<Vec<_>>();
    assert_eq!(
        replies,
        ["echo: plain"],
        "one actual ACP prompt reached the synthetic provider"
    );
}

fn original_prompt(session: SessionId) -> SubmitPrompt {
    SubmitPrompt {
        session,
        message: ClientMessageId::random(),
        content: vec![ContentBlock::Text {
            text: "plain".to_owned(),
        }],
        delivery: SubmissionDelivery::Start,
        native_command: None,
    }
}

async fn ready(client: &NodeClient, session: SessionId) {
    let mut progress = client.follow(session, EventSeq::ZERO).await.unwrap();
    while let Some(record) = progress.next().await {
        if matches!(
            record.unwrap().event,
            SessionEvent::Status {
                status: SessionStatus::Running
            }
        ) {
            return;
        }
    }
    panic!("the registered synthetic provider never became ready");
}

async fn release_provider(mut gate: TcpStream) {
    gate.write_all(&[1]).await.unwrap();
}

struct Fixture {
    root: TempDir,
    provider: TcpListener,
}

impl Fixture {
    async fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let provider = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let data = DataDir::new(root.path().join("data"));
        data.prepare().unwrap();
        std::fs::create_dir(root.path().join("home")).unwrap();
        let bin = root.path().join("bin");
        std::fs::create_dir(&bin).unwrap();
        drop(
            install(
                &bin,
                HarnessKind::ClaudeCode,
                Role::Terminal,
                &Fake::Tui.path().unwrap(),
            )
            .unwrap(),
        );
        drop(
            install(
                &bin,
                HarnessKind::ClaudeCode,
                Role::Structured,
                &Fake::Acp.path().unwrap(),
            )
            .unwrap(),
        );
        std::fs::write(
            data.profiles_path(),
            format!(
                "[profiles.receipt]\nharness = \"claude\"\nenv = {{ FAKE_ACP_PROMPT_GATE = \"{}\" }}\n",
                provider.local_addr().unwrap(),
            ),
        ).unwrap();
        Self { root, provider }
    }

    fn root(&self) -> &Path {
        self.root.path()
    }

    async fn start(&self) -> Node {
        let mut config = Config::new(
            DataDir::new(self.root().join("data")),
            HarnessEnv::new(self.root().join("home")),
        );
        config.bind = None;
        let git = which::which("git").unwrap();
        config.harness_lookup =
            Lookup::new([self.root().join("bin"), git.parent().unwrap().to_path_buf()]);
        Node::start(config).await.unwrap()
    }

    async fn workspace_start(&self, node: &Node, device: DeviceId) -> CreateWorkspaceSession {
        let root = self.root().join("project");
        let git = which::which("git").unwrap();
        crate::service::registry::restore_tests::seed_repo(&git, self.root(), &root);
        let workspaces = &node.secure.service.0.workspaces;
        let project = workspaces.add_project(root, None).await.unwrap();
        let admitted = workspaces.admit_project(project.id).await.unwrap();
        let installed = workspaces
            .provision_workspace(
                WorkspaceId::random(),
                admitted,
                WorkspaceProvision {
                    project: project.id,
                    isolation: WorkspaceIsolation::Local,
                    automation: WorkspaceAutomation::Allowed,
                    title: None,
                    visibility: WorkspaceVisibility::Foreground,
                },
                Creator::Device { id: device },
            )
            .await
            .unwrap()
            .descriptor;
        CreateWorkspaceSession {
            node: node.secure.lifecycle.watch_info().borrow().id,
            workspace: installed.id,
            root: installed.root(),
            expected: installed.revision,
            spec: Box::new(
                SessionSpec::new(
                    HarnessKind::ClaudeCode,
                    SessionMode::Structured {
                        model: None,
                        resume: None,
                        options: Vec::new(),
                    },
                )
                .with_profile("receipt".parse().unwrap()),
            ),
        }
    }

    async fn provider_arrived(&self) -> TcpStream {
        let (mut stream, _) = self.provider.accept().await.unwrap();
        let length = usize::try_from(stream.read_u32().await.unwrap()).unwrap();
        assert!(length > 0 && length <= vessel_testkit::LOAD_GATE_SESSION_MAX_BYTES);
        let mut session = vec![0; length];
        let _read = stream.read_exact(&mut session).await.unwrap();
        stream
    }
}
