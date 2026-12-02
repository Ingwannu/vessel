use super::*;
use crate::{
    areas::session::Open,
    shell::{Shell, language_tests},
};
use chrono::{TimeDelta, Utc};
use gpui::TestAppContext;
use vessel_app_link::{Command, Link, sessions::Binding};
use vessel_app_view::{
    layout::{HostAlias, LayoutKey, OpenIntent, Placement, Target},
    machine_book::Name,
    sessions::SessionAddress,
};
use vessel_proto::{ContentBlock, Delivered, Delivery, timeline::ClientMessageId};

fn pending(node: NodeId, session: SessionId) -> PendingPrompt {
    PendingPrompt {
        node,
        session,
        message: ClientMessageId::random(),
        draft_at: Some(Utc::now()),
        workspace: None,
        text: "original unresolved prompt".to_owned(),
        content: vec![ContentBlock::Text {
            text: "original unresolved prompt".to_owned(),
        }],
        files: Vec::new(),
        delivery: Delivery::Start,
        identified: false,
    }
}

fn open_fixture(
    shell: &mut Shell,
    address: SessionAddress,
    window: &mut vessel_app_kit::ui::Window,
    cx: &mut vessel_app_kit::ui::Context<'_, Shell>,
) {
    window.activate_window();
    let session = address.session;
    let machine = Name::parse("fixture").unwrap();
    shell.open_session(
        Open {
            machine: machine.as_str().to_owned(),
            session,
            title: "fixture session".to_owned(),
            agent: String::new(),
            structured: true,
            live: true,
            archived_at: None,
            binding: Some(Binding::for_address(machine, address)),
        },
        window,
        cx,
    );
    let _tab = shell
        .layout_open_target(
            &LayoutKey::Session {
                machine: HostAlias::parse("fixture").unwrap(),
                session,
            },
            Target::Agent(session),
            OpenIntent::Reveal,
            Placement::Focused,
            window,
            cx,
        )
        .unwrap();
}

#[gpui::test]
fn reopening_uncertain_prompt_keeps_newer_draft_and_never_dispatches(cx: &mut TestAppContext) {
    language_tests::init(cx);
    let (link, mut commands) = Link::detached(64).unwrap();
    let (shell, cx) = cx.add_window_view(move |window, cx| Shell::with_test_link(window, cx, link));
    cx.simulate_resize(gpui::size(gpui::px(1280.0), gpui::px(900.0)));
    let node = NodeId::random();
    let session = SessionId::random();
    let previous = pending(node, session);
    let path = std::env::temp_dir().join(format!("vessel-uncertain-{session}"));
    let store = Store::at(&path).unwrap();
    store.begin_prompt(previous.clone()).unwrap();
    drop(store);
    let reopened = Store::at(&path).unwrap();
    let restored = Restore::read(
        &reopened,
        &vessel_app_view::composer::drafts::Drafts::default(),
    )
    .unwrap();
    shell.update_in(cx, |shell, window, cx| {
        let key = DraftKey::Session { session };
        let other = DraftKey::Session {
            session: SessionId::random(),
        };
        let _later = shell
            .areas
            .composer
            .drafts
            .keep(key, "newer draft", Utc::now());
        let _other = shell
            .areas
            .composer
            .drafts
            .keep(other, "sibling draft", Utc::now());
        let _manifest = restored.apply(&mut shell.areas);
        open_fixture(shell, SessionAddress { node, session }, window, cx);
        assert_eq!(shell.composer_destination(), Some(key));
        assert_eq!(shell.areas.session.composer.text(cx), "newer draft");
        assert_eq!(shell.areas.composer.drafts.text(other), "sibling draft");
        assert_eq!(
            shell.areas.composer.local.prompts.get(&(node, session)),
            Some(&previous)
        );
        assert!(shell.composer_attachments_blocked(key));
        shell.submit_prompt("newer draft".to_owned(), window, cx);
        assert_eq!(shell.areas.session.composer.text(cx), "newer draft");
    });
    cx.run_until_parked();
    assert!(cx.debug_bounds("composer-recovered-prompt").is_some());
    assert!(
        std::iter::from_fn(|| commands.try_recv().ok()).all(|command| !matches!(
            command,
            Command::Prompt { .. }
                | Command::Resume { .. }
                | Command::Files(vessel_app_link::attachments::Files::Prompt(_))
        ))
    );
    std::fs::remove_dir_all(path).unwrap();
}

#[gpui::test]
fn accepted_restart_projection_consumes_only_the_captured_draft_version(cx: &mut TestAppContext) {
    language_tests::init(cx);
    let (shell, cx) = cx.add_window_view(Shell::without_io);
    shell.update_in(cx, |shell, _, _cx| {
        let node = NodeId::random();
        let first = pending(node, SessionId::random());
        let later = pending(node, SessionId::random());
        let original_key = DraftKey::Session {
            session: first.session,
        };
        let newer_key = DraftKey::Session {
            session: later.session,
        };
        let _first =
            shell
                .areas
                .composer
                .drafts
                .keep(original_key, &first.text, first.draft_at.unwrap());
        let _later = shell.areas.composer.drafts.keep(
            newer_key,
            &later.text,
            later
                .draft_at
                .unwrap()
                .checked_add_signed(TimeDelta::seconds(1))
                .unwrap(),
        );
        let restored = Restore {
            manifest: Manifest::default(),
            files: Vec::new(),
            prompts: [first.clone(), later.clone()]
                .into_iter()
                .map(|prompt| KeptPrompt {
                    prompt,
                    accepted: Some(Delivered::Started),
                })
                .collect(),
        };
        let _manifest = restored.apply(&mut shell.areas);
        assert_eq!(shell.areas.composer.drafts.text(original_key), "");
        assert_eq!(shell.areas.composer.drafts.text(newer_key), later.text);
        assert!(!shell.composer_attachments_blocked(original_key));
        assert!(!shell.composer_attachments_blocked(newer_key));
    });
}

#[gpui::test]
fn ordinary_native_prompt_carries_the_exact_draft_version_to_the_durable_sender(
    cx: &mut TestAppContext,
) {
    use vessel_app_view::{
        Machine, Reach,
        connection::{ConnectionEpochs, MachineKey},
    };
    language_tests::init(cx);
    let (link, mut commands) = Link::detached(64).unwrap();
    let (shell, cx) = cx.add_window_view(move |window, cx| Shell::with_test_link(window, cx, link));
    let address = SessionAddress {
        node: NodeId::random(),
        session: SessionId::random(),
    };
    let connection = ConnectionEpochs::default()
        .admit(MachineKey::from_book("fixture"), address.node)
        .unwrap();
    let at = Utc::now();
    shell.update_in(cx, |shell, window, cx| {
        shell.areas.composer.local.production = true;
        shell.fleet.machines = vec![Machine {
            node: Some(connection.node()),
            connection_epoch: Some(connection.epoch()),
            reach: Reach::Online,
            ..Machine::unreachable("fixture".to_owned(), "synthetic machine")
        }];
        open_fixture(shell, address, window, cx);
        let key = DraftKey::Session {
            session: address.session,
        };
        let _draft = shell.areas.composer.drafts.keep(key, "ordinary input", at);
        shell
            .areas
            .session
            .composer
            .set_text("ordinary input", window, cx);
        shell.submit_prompt("ordinary input".to_owned(), window, cx);
    });
    let payloads = std::iter::from_fn(|| commands.try_recv().ok())
        .filter_map(|command| {
            assert!(!matches!(command, Command::Prompt { .. }));
            if let Command::Files(vessel_app_link::attachments::Files::Prompt(prompt)) = command {
                Some(prompt)
            } else {
                None
            }
        })
        .collect::<Vec<_>>();
    let [sent] = payloads.as_slice() else {
        panic!("one normal prompt, through the durable sender");
    };
    let held = sent.recovery.as_ref().unwrap();
    assert_eq!(held.draft_at, Some(at));
    assert_eq!(sent.connection, connection);
    assert_eq!(sent.expected_node, address.node);
    assert_eq!(sent.session, address.session);
    assert_eq!(sent.text, "ordinary input");
}
