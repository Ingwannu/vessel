use super::*;
use crate::{areas::session::Open, shell::language_tests};
use chrono::Utc;
use gpui::TestAppContext;
use vessel_app_link::{Link, attachments::local::PendingPrompt, sessions::Binding};
use vessel_app_view::{
    Machine, Reach,
    composer::drafts::DraftKey,
    connection::{ConnectionContext, ConnectionEpochs, MachineKey},
    machine_book::Name,
    sessions::SessionAddress,
};
use vessel_proto::{ContentBlock, NodeId, SessionId, timeline::ClientMessageId};

fn admit(shell: &mut Shell, connection: &ConnectionContext, protocol: ProtocolVersion) {
    shell.fleet.machines = vec![Machine {
        node: Some(connection.node()),
        connection_epoch: Some(connection.epoch()),
        protocol: Some(protocol),
        reach: Reach::Online,
        ..Machine::unreachable("fixture".to_owned(), "synthetic peer")
    }];
}

#[gpui::test]
fn reopened_lookup_refuses_prior_peer_and_changed_host_then_releases_only_exact_acceptance(
    cx: &mut TestAppContext,
) {
    language_tests::init(cx);
    let (link, mut commands) = Link::detached(64).unwrap();
    let (shell, cx) = cx.add_window_view(move |window, cx| Shell::with_test_link(window, cx, link));
    let session = SessionId::random();
    let node = NodeId::random();
    let key = DraftKey::Session { session };
    let mut epochs = ConnectionEpochs::default();
    let machine = MachineKey::from_book("fixture");
    let old = epochs.admit(machine.clone(), node).unwrap();
    let changed = epochs.admit(machine.clone(), NodeId::random()).unwrap();
    let fresh = epochs.admit(machine, node).unwrap();
    let record = pending_prompt(node, session);
    // Fixture negotiation uses adjacent versions without assigning the shared
    // capability. Both wrappers use those versions in the production guard.
    let required = PROMPT_RECEIPT_PROTOCOL.unwrap_or(ProtocolVersion::new(52));
    let preceding = ProtocolVersion::new(required.get().checked_sub(1).unwrap());
    shell.update_in(cx, |shell, window, cx| {
        admit(shell, &old, preceding);
        let _held = shell
            .areas
            .composer
            .local
            .prompts
            .insert((node, session), record.clone());
        let _typed = shell
            .areas
            .composer
            .drafts
            .keep(key, "newer text", Utc::now());
        shell.open_session(
            Open {
                machine: "fixture".to_owned(),
                session,
                title: "synthetic session".to_owned(),
                agent: String::new(),
                structured: true,
                live: true,
                archived_at: None,
                binding: Some(Binding::for_address(
                    Name::parse("fixture").unwrap(),
                    SessionAddress { node, session },
                )),
            },
            window,
            cx,
        );
        shell.observe_prompt_at(Some(required), cx);
        assert!(shell.areas.composer.local.lookup.is_none());
        assert!(shell.composer_attachments_blocked(key));
    });
    assert!(lookups(&mut commands).is_empty());

    shell.update(cx, |shell, cx| {
        admit(shell, &old, required);
        shell.observe_prompt_at(Some(required), cx);
    });
    let mut sent = lookups(&mut commands);
    let first = sent.pop().expect("one permitted read-only lookup");
    assert!(sent.is_empty());
    assert_eq!(first.request, record.lookup().unwrap());
    shell.update(cx, |shell, cx| {
        shell.receipt_answered_at(&first, None, Some(required), cx);
        assert!(shell.composer_attachments_blocked(key));
        admit(shell, &changed, required);
        shell.observe_prompt_at(Some(required), cx);
        shell.receipt_answered_at(&first, Some(Delivered::Started), Some(required), cx);
        assert!(shell.composer_attachments_blocked(key));
    });
    assert!(lookups(&mut commands).is_empty());

    shell.update(cx, |shell, cx| {
        admit(shell, &fresh, required);
        shell.observe_prompt_at(Some(required), cx);
    });
    let mut sent = lookups(&mut commands);
    let current = sent
        .pop()
        .expect("same original peer can observe after reconnect");
    assert!(sent.is_empty());
    assert_eq!(current.connection, fresh);
    assert_eq!(current.request, first.request);
    shell.update(cx, |shell, cx| {
        let mut wrong = current.clone();
        wrong.request.request.message = ClientMessageId::random();
        shell.receipt_answered_at(&wrong, Some(Delivered::Started), Some(required), cx);
        assert!(shell.composer_attachments_blocked(key));
        shell.receipt_answered_at(&current, Some(Delivered::Started), Some(required), cx);
        assert!(!shell.composer_attachments_blocked(key));
        assert_eq!(shell.areas.composer.drafts.text(key), "newer text");
        assert_eq!(shell.areas.session.composer.text(cx), "newer text");
    });
    assert!(lookups(&mut commands).is_empty());
}

fn pending_prompt(node: NodeId, session: SessionId) -> PendingPrompt {
    PendingPrompt {
        node,
        session,
        message: ClientMessageId::random(),
        text: "original prompt".to_owned(),
        draft_at: None,
        workspace: None,
        content: vec![ContentBlock::Text {
            text: "original prompt".to_owned(),
        }],
        files: Vec::new(),
        delivery: Delivery::Start,
        identified: true,
    }
}

fn lookups(commands: &mut tokio::sync::mpsc::Receiver<Command>) -> Vec<ReceiptLookup> {
    std::iter::from_fn(|| commands.try_recv().ok())
        .filter_map(|command| {
            assert!(!matches!(
                command,
                Command::Prompt { .. }
                    | Command::Create(_)
                    | Command::Start { .. }
                    | Command::Files(Files::Prompt(_) | Files::Create(_))
            ));
            if let Command::Files(Files::ObservePrompt(lookup)) = command {
                Some(*lookup)
            } else {
                None
            }
        })
        .collect()
}
