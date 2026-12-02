use super::*;
use crate::{
    areas::{composer::attach::Waiting, session::Open},
    shell::language_tests,
};
use gpui::{Modifiers, TestAppContext, px, size};
use vessel_app_link::{Link, sessions::Binding};
use vessel_app_view::{
    Machine, Reach,
    composer::{
        context::{ContextAttachment, ContextId, ContextKind, ContextText, ContextTitle, Payload},
        tray::Origin,
    },
    connection::ConnectionContext,
    layout::{HostAlias, LayoutKey, OpenIntent, Placement, Target},
    machine_book::Name,
    sessions::SessionAddress,
};
use vessel_proto::{AttachmentId, AttachmentKind, AttachmentRef, Delivery, NodeId};

mod preparation;

#[gpui::test]
fn uncertainty_keeps_exact_payload_and_only_matching_completion_can_consume_it(
    cx: &mut TestAppContext,
) {
    language_tests::init(cx);
    let (shell, cx) = cx.add_window_view(Shell::without_io);
    shell.update_in(cx, |shell, window, cx| {
        let session = SessionId::random();
        let node = NodeId::random();
        let key = DraftKey::Session { session };
        let item = ContextAttachment::Snapshot {
            kind: ContextKind::Review,
            payload: Payload {
                id: ContextId::parse("review").unwrap(),
                title: ContextTitle::parse("Review").unwrap(),
                text: ContextText::parse("review context").unwrap(),
                url: None,
            },
        };
        let tray = shell.areas.composer.contexts.tray(key);
        tray.add(item).unwrap();
        let context = tray.prepare().unwrap();
        let _previous = shell.areas.composer.sends.insert(
            session,
            Waiting {
                connection: crate::areas::composer::prepared::tests::connection(node),
                message: vessel_proto::timeline::ClientMessageId::random(),
                machine: Name::parse("fixture").unwrap(),
                expected_node: node,
                text: String::new(),
                context,
                queued: Vec::new(),
                delivery: Delivery::Start,
                creation: None,
                draft_at: None,
                workspace: None,
                local_files: Vec::new(),
                phase: Phase::Preparing,
            },
        );
        shell.composer_pump(session, cx);
        let Phase::Submitting(payload) = &shell.areas.composer.sends[&session].phase else {
            panic!("context-only payload must dispatch exactly once");
        };
        let payload = Arc::clone(payload);
        assert_eq!(payload.context.as_ref().unwrap().attachments().count(), 1);
        shell.composer_submitted(Arc::new((*payload).clone()), Ok(Delivered::Started), cx);
        assert!(
            shell.areas.composer.sends.contains_key(&session),
            "equal values are not this operation's ownership handle"
        );
        shell.composer_submitted(Arc::clone(&payload), Err(SubmitFailure::TimedOut), cx);
        shell.composer_pump(session, cx);
        let Phase::Retained {
            payload: retained, ..
        } = &shell.areas.composer.sends[&session].phase
        else {
            panic!("uncertainty must retain the immutable payload");
        };
        assert!(Arc::ptr_eq(retained, &payload));
        assert!(
            shell.areas.composer.sends[&session]
                .phase
                .unsent_payload()
                .is_none()
        );
        shell.edit_unsent_attachment(&payload, window, cx);
        assert!(
            shell
                .areas
                .composer
                .contexts
                .get(key)
                .unwrap()
                .has_retained()
        );
        shell.composer_submitted(payload, Ok(Delivered::Started), cx);
        assert!(
            shell.areas.composer.sends.contains_key(&session),
            "a late duplicate must not unlock unknown delivery"
        );
    });
}

fn open_attachment_session(
    shell: &mut Shell,
    address: SessionAddress,
    machine: &Name,
    window: &mut Window,
    cx: &mut Context<'_, Shell>,
) {
    window.activate_window();
    shell.open_session(
        Open {
            machine: machine.as_str().to_owned(),
            session: address.session,
            title: "attachment fixture".to_owned(),
            agent: "fixture harness".to_owned(),
            structured: true,
            live: true,
            archived_at: None,
            binding: Some(Binding::for_address(machine.clone(), address)),
        },
        window,
        cx,
    );
    let _tab = shell
        .layout_open_target(
            &LayoutKey::Session {
                machine: HostAlias::parse(machine.as_str()).unwrap(),
                session: address.session,
            },
            Target::Agent(address.session),
            OpenIntent::Reveal,
            Placement::Focused,
            window,
            cx,
        )
        .unwrap();
    shell.areas.session.composer.focus(window, cx);
}

fn dispatch_fixture(
    shell: &mut Shell,
    address: SessionAddress,
    machine: Name,
    cx: &mut Context<'_, Shell>,
) -> Arc<WithFiles> {
    let SessionAddress { node, session } = address;
    let key = DraftKey::Session { session };
    let files = shell.areas.composer.trays.tray(key);
    let file = files
        .add("fixture.png", 1, Origin::Pasted(Arc::from([1_u8])))
        .unwrap();
    files.uploaded(
        file,
        AttachmentRef {
            id: AttachmentId::random(),
            name: "fixture.png".parse().unwrap(),
            mime: "image/png".parse().unwrap(),
            kind: AttachmentKind::Image,
            size: 1,
        },
    );
    let contexts = shell.areas.composer.contexts.tray(key);
    contexts
        .add(ContextAttachment::Snapshot {
            kind: ContextKind::ChatHistory,
            payload: Payload {
                id: ContextId::parse("history").unwrap(),
                title: ContextTitle::parse("History").unwrap(),
                text: ContextText::parse("fixture history").unwrap(),
                url: None,
            },
        })
        .unwrap();
    let context = contexts.prepare().unwrap();
    drop(shell.areas.composer.sends.insert(
        session,
        Waiting {
            connection: crate::areas::composer::prepared::tests::connection(node),
            message: vessel_proto::timeline::ClientMessageId::random(),
            machine,
            expected_node: node,
            text: "unsent message".to_owned(),
            context,
            queued: Vec::new(),
            phase: Phase::Preparing,
            draft_at: None,
            workspace: None,
            local_files: Vec::new(),
            delivery: Delivery::Start,
            creation: None,
        },
    ));
    shell.composer_pump(session, cx);
    let Phase::Submitting(payload) = &shell.areas.composer.sends[&session].phase else {
        panic!("uploaded payload should dispatch");
    };
    Arc::clone(payload)
}

fn publish_admission(
    shell: &mut Shell,
    connection: &ConnectionContext,
    cx: &mut Context<'_, Shell>,
) {
    shell.fleet.machines = vec![Machine {
        node: Some(connection.node()),
        connection_epoch: Some(connection.epoch()),
        reach: Reach::Online,
        ..Machine::unreachable(connection.machine().as_str().to_owned(), "fixture")
    }];
    cx.notify();
}

fn one_submission(inbox: &mut tokio::sync::mpsc::Receiver<Command>) -> Arc<WithFiles> {
    let submissions: Vec<_> = std::iter::from_fn(|| inbox.try_recv().ok())
        .filter_map(|command| {
            if let Command::Files(Files::Prompt(payload)) = command {
                Some(payload)
            } else {
                None
            }
        })
        .collect();
    let [payload]: [Arc<WithFiles>; 1] = submissions.try_into().expect("one attachment dispatch");
    payload
}

fn assert_edited_draft(shell: &mut Shell, payload: &WithFiles, cx: &mut Context<'_, Shell>) {
    let key = DraftKey::Session {
        session: payload.session,
    };
    let merged = "unsent message\n\ntyped while waiting";
    assert_eq!(shell.areas.session.composer.text(cx), merged);
    assert_eq!(shell.areas.composer.drafts.text(key), merged);
    assert!(!shell.areas.composer.sends.contains_key(&payload.session));
    assert_eq!(
        shell.areas.composer.trays.get(key).unwrap().readiness(),
        Readiness::Ready(payload.attachments.clone())
    );
    let tray = shell.areas.composer.contexts.get_mut(key).unwrap();
    assert_eq!(tray.prepare().unwrap().unwrap().attachments().count(), 1);
}

#[gpui::test]
fn edit_draft_restores_the_unsent_attachment_message_without_dispatching(cx: &mut TestAppContext) {
    language_tests::init(cx);
    let (link, mut inbox) = Link::detached(32).unwrap();
    let (shell, cx) = cx.add_window_view(move |window, cx| Shell::with_test_link(window, cx, link));
    cx.simulate_resize(size(px(1280.0), px(900.0)));
    let address = SessionAddress {
        node: NodeId::random(),
        session: SessionId::random(),
    };
    let session = address.session;
    let key = DraftKey::Session { session };
    let payload = shell.update_in(cx, |shell, window, cx| {
        let machine = Name::parse("fixture").unwrap();
        open_attachment_session(shell, address, &machine, window, cx);
        assert_eq!(shell.composer_destination(), Some(key));
        let payload = dispatch_fixture(shell, address, machine, cx);
        publish_admission(shell, &payload.connection, cx);
        payload
    });
    cx.run_until_parked();
    cx.simulate_input("typed while waiting");
    shell.update_in(cx, |shell, window, cx| {
        shell.composer_submitted(Arc::clone(&payload), Err(SubmitFailure::NotSent), cx);
        shell.edit_unsent_attachment(&Arc::new((*payload).clone()), window, cx);
        assert_eq!(shell.areas.session.composer.text(cx), "typed while waiting");
        assert!(shell.areas.composer.sends.contains_key(&session));
    });
    cx.run_until_parked();
    assert!(Arc::ptr_eq(&one_submission(&mut inbox), &payload));
    let retry = cx
        .debug_bounds("attachment-retry-payload")
        .expect("Retry button");
    cx.simulate_click(retry.center(), Modifiers::none());
    cx.run_until_parked();
    let attempt = one_submission(&mut inbox);
    assert_eq!(*attempt, *payload);
    assert!(!Arc::ptr_eq(&attempt, &payload));
    assert!(cx.debug_bounds("attachment-edit-draft").is_none());
    shell.update_in(cx, |shell, window, cx| {
        shell.edit_unsent_attachment(&payload, window, cx);
        shell.composer_submitted(Arc::clone(&attempt), Err(SubmitFailure::NotSent), cx);
        shell.edit_unsent_attachment(&payload, window, cx);
        assert!(
            shell.areas.composer.sends[&session]
                .phase
                .unsent_payload()
                .is_some_and(|current| Arc::ptr_eq(current, &attempt))
        );
        assert_eq!(shell.areas.session.composer.text(cx), "typed while waiting");
    });
    cx.run_until_parked();
    let control = cx
        .debug_bounds("attachment-edit-draft")
        .expect("Edit draft button");
    cx.simulate_click(control.center(), Modifiers::none());
    cx.run_until_parked();
    shell.update_in(cx, |shell, window, cx| {
        let replacement = crate::areas::composer::prepared::tests::connection(NodeId::random());
        publish_admission(shell, &replacement, cx);
        let text = shell.areas.session.composer.text(cx);
        shell.submit_prompt(text, window, cx);
        assert_edited_draft(shell, &payload, cx);
    });
    assert!(cx.debug_bounds("attachment-edit-draft").is_none());
    assert!(
        std::iter::from_fn(|| inbox.try_recv().ok()).all(|command| !matches!(
            command,
            Command::Prompt { .. }
                | Command::Start { .. }
                | Command::Create(_)
                | Command::Resume { .. }
                | Command::Files(
                    Files::Prompt(_) | Files::Send(_) | Files::Create(_) | Files::Wake(_)
                )
        ))
    );
}

#[gpui::test]
fn context_only_submission_does_not_evict_a_full_book_of_unrelated_byte_trays(
    cx: &mut TestAppContext,
) {
    language_tests::init(cx);
    let (shell, cx) = cx.add_window_view(Shell::without_io);
    shell.update_in(cx, |shell, _window, cx| {
        let mut siblings = Vec::new();
        for _ in 0..vessel_app_view::composer::trays::Trays::MAX {
            let key = DraftKey::Session {
                session: SessionId::random(),
            };
            shell.composer_add(
                key,
                vec![crate::areas::composer::attach::Incoming::pasted(
                    "image/png",
                    vec![1],
                )],
                cx,
            );
            siblings.push(key);
        }
        let session = SessionId::random();
        let node = NodeId::random();
        let target = DraftKey::Session { session };
        let tray = shell.areas.composer.contexts.tray(target);
        tray.add(ContextAttachment::Snapshot {
            kind: ContextKind::Review,
            payload: Payload {
                id: ContextId::parse("review").unwrap(),
                title: ContextTitle::parse("Review").unwrap(),
                text: ContextText::parse("context only").unwrap(),
                url: None,
            },
        })
        .unwrap();
        let context = tray.prepare().unwrap();
        drop(shell.areas.composer.sends.insert(
            session,
            Waiting {
                connection: crate::areas::composer::prepared::tests::connection(node),
                message: vessel_proto::timeline::ClientMessageId::random(),
                machine: Name::parse("fixture").unwrap(),
                expected_node: node,
                text: String::new(),
                context,
                queued: Vec::new(),
                phase: Phase::Preparing,
                draft_at: None,
                workspace: None,
                local_files: Vec::new(),
                delivery: Delivery::Start,
                creation: None,
            },
        ));
        shell.composer_pump(session, cx);
        assert!(matches!(
            shell.areas.composer.sends[&session].phase,
            Phase::Submitting(_)
        ));
        assert!(
            siblings
                .into_iter()
                .all(|key| shell.composer_has_files(key))
        );
        assert!(shell.areas.composer.trays.get(target).is_none());
    });
}
