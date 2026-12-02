//! Exercise refusal during a tab switch through the real draft recovery control.
use super::*;
use crate::areas::session::Open;
use gpui::{Modifiers, px, size};
use vessel_app_kit::ui::Window;
use vessel_app_link::{Link, attachments::Step, sessions::Binding};
use vessel_app_view::{
    Machine, Reach,
    composer::tray::{Again, Item, ItemKey, ItemState, Origin, Problem},
    connection::{ConnectionContext, ConnectionEpochs, MachineKey},
    layout::{HostAlias, LayoutKey, OpenIntent, Placement, Target},
    sessions::SessionAddress,
};
use vessel_proto::{
    AgentAbilities, AttachmentId, AttachmentKind, AttachmentLimits, AttachmentRef,
    timeline::ClientMessageId,
};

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

fn send_with_two_files(
    shell: &mut Shell,
    key: DraftKey,
    message: ClientMessageId,
    window: &mut Window,
    cx: &mut Context<'_, Shell>,
) -> [ItemKey; 2] {
    let tray = shell.areas.composer.trays.tray(key);
    tray.target(Some(vessel_app_view::composer::tray::Target {
        abilities: Some(AgentAbilities::default()),
        limits: AttachmentLimits::DEFAULT,
    }));
    let keys = ["refused.txt", "sibling.txt"].map(|name| {
        tray.add(name, 1, Origin::Pasted(Arc::from([1_u8])))
            .unwrap()
    });
    let contexts = shell.areas.composer.contexts.tray(key);
    contexts
        .add(ContextAttachment::Snapshot {
            kind: ContextKind::Review,
            payload: Payload {
                id: ContextId::parse("review").unwrap(),
                title: ContextTitle::parse("Review").unwrap(),
                text: ContextText::parse("review context").unwrap(),
                url: None,
            },
        })
        .unwrap();
    assert!(shell.session_sends_files(message, "original prompt", Delivery::Start, window, cx));
    keys
}

fn assert_only_initial_uploads(
    inbox: &mut tokio::sync::mpsc::Receiver<Command>,
    session: SessionId,
    message: &ClientMessageId,
    keys: &[ItemKey],
) {
    let sent = std::iter::from_fn(|| inbox.try_recv().ok())
        .filter_map(|command| {
            assert!(!matches!(
                command,
                Command::Prompt { .. }
                    | Command::Start { .. }
                    | Command::Create(_)
                    | Command::Resume { .. }
                    | Command::Files(Files::Prompt(_) | Files::Create(_) | Files::Wake(_))
            ));
            if let Command::Files(Files::Send(file)) = command {
                assert_eq!(file.session, session);
                assert_eq!(&file.message, message);
                Some(file.key)
            } else {
                None
            }
        })
        .collect::<Vec<_>>();
    assert_eq!(sent.as_slice(), keys);
}

fn assert_refused_file_and_uploaded_sibling(
    items: &[Item],
    refused: ItemKey,
    sibling: ItemKey,
    uploaded: &AttachmentRef,
) {
    let [first, second] = items else {
        panic!("both original attachments remain")
    };
    assert_eq!(first.key, refused);
    assert!(matches!(
        &first.state,
        ItemState::Failed { problem: Problem::Node(why), again: Again::Never }
            if why == "fixture refusal"
    ));
    assert_eq!(second.key, sibling);
    assert_eq!(second.state, ItemState::Uploaded(uploaded.clone()));
}

#[gpui::test]
fn edit_draft_after_refused_upload_preserves_original_session_and_sibling_files(
    cx: &mut TestAppContext,
) {
    language_tests::init(cx);
    let (link, mut inbox) = Link::detached(64).unwrap();
    let (shell, cx) = cx.add_window_view(move |window, cx| Shell::with_test_link(window, cx, link));
    cx.simulate_resize(size(px(1280.0), px(900.0)));
    let node = NodeId::random();
    let session = SessionId::random();
    let other = SessionId::random();
    let address = SessionAddress { node, session };
    let other_address = SessionAddress {
        node,
        session: other,
    };
    let key = DraftKey::Session { session };
    let other_key = DraftKey::Session { session: other };
    let machine = Name::parse("fixture").unwrap();
    let message = ClientMessageId::random();
    let [refused, sibling] = shell.update_in(cx, |shell, window, cx| {
        publish_admission(
            shell,
            &crate::areas::composer::prepared::tests::connection(node),
            cx,
        );
        open_attachment_session(shell, address, &machine, window, cx);
        let keys = send_with_two_files(shell, key, message.clone(), window, cx);
        open_attachment_session(shell, other_address, &machine, window, cx);
        assert_eq!(shell.composer_destination(), Some(other_key));
        shell
            .areas
            .session
            .composer
            .set_text("other draft", window, cx);
        shell.composer_upload(
            session,
            &message,
            keys[0],
            Step::Failed {
                problem: Problem::Node("fixture refusal".to_owned()),
                again: Again::Never,
            },
            cx,
        );
        keys
    });
    cx.run_until_parked();
    assert!(cx.debug_bounds("attachment-edit-before-prompt").is_none());
    shell.update_in(cx, |shell, window, cx| {
        assert_eq!(shell.areas.session.composer.text(cx), "other draft");
        open_attachment_session(shell, address, &machine, window, cx);
        assert_eq!(shell.composer_destination(), Some(key));
        shell
            .areas
            .session
            .composer
            .set_text("newer edit", window, cx);
    });
    cx.run_until_parked();
    assert!(cx.debug_bounds("attachment-edit-before-prompt").is_none());
    let uploaded = AttachmentRef {
        id: AttachmentId::random(),
        name: "sibling.txt".parse().unwrap(),
        mime: "text/plain".parse().unwrap(),
        kind: AttachmentKind::File,
        size: 1,
    };
    shell.update_in(cx, |shell, _, cx| {
        shell.composer_upload(session, &message, sibling, Step::Done(uploaded.clone()), cx);
    });
    cx.run_until_parked();
    let edit = cx
        .debug_bounds("attachment-edit-before-prompt")
        .expect("Edit draft after the sibling settles");
    cx.simulate_click(edit.center(), Modifiers::none());
    cx.run_until_parked();
    shell.update_in(cx, |shell, window, cx| {
        let merged = "original prompt\n\nnewer edit";
        assert_eq!(shell.areas.session.composer.text(cx), merged);
        assert_eq!(shell.areas.composer.drafts.text(key), merged);
        assert!(!shell.areas.composer.sends.contains_key(&session));
        let items = shell.areas.composer.trays.get(key).unwrap().items();
        assert_refused_file_and_uploaded_sibling(items, refused, sibling, &uploaded);
        let replacement = crate::areas::composer::prepared::tests::connection(NodeId::random());
        publish_admission(shell, &replacement, cx);
        let text = shell.areas.session.composer.text(cx);
        shell.submit_prompt(text, window, cx);
        assert_eq!(shell.areas.session.composer.text(cx), merged);
        assert!(!shell.areas.composer.sends.contains_key(&session));
        let context = shell.areas.composer.contexts.get_mut(key).unwrap();
        assert_eq!(context.prepare().unwrap().unwrap().attachments().count(), 1);
        open_attachment_session(shell, other_address, &machine, window, cx);
        assert_eq!(shell.areas.session.composer.text(cx), "other draft");
        assert_eq!(shell.areas.composer.drafts.text(key), merged);
    });
    assert_only_initial_uploads(&mut inbox, session, &message, &[refused, sibling]);
}

#[gpui::test]
fn failed_file_retry_uses_original_session_after_reconnect_and_rejects_a_retired_upload(
    cx: &mut TestAppContext,
) {
    language_tests::init(cx);
    let (link, mut inbox) = Link::detached(64).unwrap();
    let (shell, cx) = cx.add_window_view(move |window, cx| Shell::with_test_link(window, cx, link));
    cx.simulate_resize(size(px(1280.0), px(900.0)));
    let node = NodeId::random();
    let session = SessionId::random();
    let key = DraftKey::Session { session };
    let machine = Name::parse("fixture").unwrap();
    let mut epochs = ConnectionEpochs::default();
    let host = MachineKey::from_book(machine.as_str());
    let original = epochs.admit(host.clone(), node).unwrap();
    let replacement = epochs.admit(host.clone(), NodeId::random()).unwrap();
    let reconnected = epochs.admit(host, node).unwrap();
    let message = ClientMessageId::random();
    let failure = || Step::Failed {
        problem: Problem::Node("fixture link retired".to_owned()),
        again: Again::Restart,
    };
    let sibling_ref = AttachmentRef {
        id: AttachmentId::random(),
        name: "sibling.txt".parse().unwrap(),
        mime: "text/plain".parse().unwrap(),
        kind: AttachmentKind::File,
        size: 1,
    };
    let [failed, sibling] = shell.update_in(cx, |shell, window, cx| {
        publish_admission(shell, &original, cx);
        open_attachment_session(
            shell,
            SessionAddress { node, session },
            &machine,
            window,
            cx,
        );
        let keys = send_with_two_files(shell, key, message.clone(), window, cx);
        let [failed, sibling] = keys;
        shell.composer_upload(session, &message, failed, failure(), cx);
        shell.composer_upload(
            session,
            &message,
            sibling,
            Step::Done(sibling_ref.clone()),
            cx,
        );
        publish_admission(shell, &replacement, cx);
        keys
    });
    cx.run_until_parked();
    assert_only_initial_uploads(&mut inbox, session, &message, &[failed, sibling]);
    let pill = cx.debug_bounds("composer-file-0").unwrap();
    cx.simulate_click(pill.center(), Modifiers::none());
    cx.run_until_parked();
    assert_only_initial_uploads(&mut inbox, session, &message, &[]);

    shell.update_in(cx, |shell, window, cx| {
        publish_admission(shell, &reconnected, cx);
        shell
            .areas
            .session
            .composer
            .set_text("newer edit", window, cx);
    });
    cx.run_until_parked();
    assert_only_initial_uploads(&mut inbox, session, &message, &[]);
    let pill = cx.debug_bounds("composer-file-0").unwrap();
    cx.simulate_click(pill.center(), Modifiers::none());
    cx.run_until_parked();

    let retried = collect_retried_uploads(&mut inbox);
    let [upload] = retried.as_slice() else {
        panic!("one explicit retry of the refused file");
    };
    assert_eq!(upload.connection, reconnected);
    assert_eq!(upload.session, session);
    assert_eq!(upload.key, failed);
    assert_ne!(upload.message, message);

    let uploaded = AttachmentRef {
        id: AttachmentId::random(),
        name: "refused.txt".parse().unwrap(),
        ..sibling_ref.clone()
    };
    shell.update_in(cx, |shell, _, cx| {
        shell.composer_upload(session, &message, failed, failure(), cx);
        let tray = shell.areas.composer.trays.get(key).unwrap();
        let [first, second] = tray.items() else {
            panic!("both original attachments remain");
        };
        assert!(matches!(first.state, ItemState::Uploading(_)));
        assert_eq!(second.state, ItemState::Uploaded(sibling_ref.clone()));
        shell.composer_upload(
            session,
            &upload.message,
            failed,
            Step::Done(uploaded.clone()),
            cx,
        );
        assert_eq!(shell.areas.session.composer.text(cx), "newer edit");
    });
    cx.run_until_parked();
    assert_original_prompt_after_retry(&mut inbox, &reconnected, session, &[uploaded, sibling_ref]);
}

fn collect_retried_uploads(inbox: &mut tokio::sync::mpsc::Receiver<Command>) -> Vec<Attach> {
    std::iter::from_fn(|| inbox.try_recv().ok())
        .filter_map(|command| {
            assert!(!matches!(command, Command::Files(Files::Prompt(_))));
            if let Command::Files(Files::Send(upload)) = command {
                Some(upload)
            } else {
                None
            }
        })
        .collect()
}

fn assert_original_prompt_after_retry(
    inbox: &mut tokio::sync::mpsc::Receiver<Command>,
    connection: &ConnectionContext,
    session: SessionId,
    attachments: &[AttachmentRef; 2],
) {
    let prompts = std::iter::from_fn(|| inbox.try_recv().ok())
        .filter_map(|command| {
            assert!(!matches!(
                command,
                Command::Files(Files::Send(_) | Files::Wake(_) | Files::Create(_))
            ));
            if let Command::Files(Files::Prompt(prompt)) = command {
                Some(prompt)
            } else {
                None
            }
        })
        .collect::<Vec<_>>();
    let [prompt] = prompts.as_slice() else {
        panic!("the completed upload sends the original prompt once");
    };
    assert_eq!(&prompt.connection, connection);
    assert_eq!(prompt.session, session);
    assert_eq!(prompt.text, "original prompt");
    assert_eq!(prompt.attachments.as_slice(), attachments);
}
