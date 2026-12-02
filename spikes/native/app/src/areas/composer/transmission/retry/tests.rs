//! Drive the notice's real retry control with an isolated link inbox.
use super::*;
use crate::{areas::session::Open, shell::language_tests};
use gpui::{Modifiers, TestAppContext, px, size};
use vessel_app_kit::ui::Window;
use vessel_app_link::{Event, Link, attachments::Answer};
use vessel_app_view::{
    Machine,
    composer::tray::Origin,
    connection::{ConnectionEpochs, MachineKey, Refusal},
    layout::{HostAlias, LayoutKey, OpenIntent, Placement, Target},
};
use vessel_proto::{
    AttachmentId, AttachmentKind, AttachmentRef, Delivered, Delivery, NodeId, SessionId,
};

fn publish_admission(
    shell: &mut Shell,
    admission: &ConnectionContext,
    cx: &mut Context<'_, Shell>,
) {
    let mut machine = Machine::unreachable(admission.machine().as_str().to_owned(), "fixture");
    machine.node = Some(admission.node());
    machine.connection_epoch = Some(admission.epoch());
    shell.fleet.machines = vec![machine];
    cx.notify();
}

fn submit_files(
    shell: &mut Shell,
    admission: &ConnectionContext,
    session: SessionId,
    window: &mut Window,
    cx: &mut Context<'_, Shell>,
) {
    window.activate_window();
    publish_admission(shell, admission, cx);
    let host = admission.machine().as_str();
    shell.open_session(
        Open {
            machine: host.to_owned(),
            session,
            title: "attachment fixture".to_owned(),
            agent: "fixture harness".to_owned(),
            structured: true,
            live: true,
            archived_at: None,
            binding: None,
        },
        window,
        cx,
    );
    let _tab = shell
        .layout_open_target(
            &LayoutKey::Session {
                machine: HostAlias::parse(host).unwrap(),
                session,
            },
            Target::Agent(session),
            OpenIntent::Reveal,
            Placement::Focused,
            window,
            cx,
        )
        .unwrap();
    let tray = shell
        .areas
        .composer
        .trays
        .tray(DraftKey::Session { session });
    for name in ["first.txt", "second.txt"] {
        let key = tray.add(name, 3, Origin::File(name.into())).unwrap();
        tray.uploaded(
            key,
            AttachmentRef {
                id: AttachmentId::random(),
                name: name.parse().unwrap(),
                mime: "text/plain".parse().unwrap(),
                kind: AttachmentKind::File,
                size: 3,
            },
        );
    }
    assert!(shell.session_sends_files(
        vessel_proto::timeline::ClientMessageId::random(),
        "sent text",
        Delivery::Start,
        window,
        cx,
    ));
    shell.areas.session.composer.focus(window, cx);
}

fn submissions(inbox: &mut tokio::sync::mpsc::Receiver<Command>) -> Vec<Arc<WithFiles>> {
    std::iter::from_fn(|| inbox.try_recv().ok())
        .filter_map(|command| {
            if let Command::Files(Files::Prompt(payload)) = command {
                Some(payload)
            } else {
                None
            }
        })
        .collect()
}

#[gpui::test]
fn retry_attachment_message_uses_same_node_after_reconnect_and_preserves_draft(
    cx: &mut TestAppContext,
) {
    language_tests::init(cx);
    let (link, mut inbox) = Link::detached(32).unwrap();
    let (shell, cx) = cx.add_window_view(move |window, cx| Shell::with_test_link(window, cx, link));
    cx.simulate_resize(size(px(1280.0), px(900.0)));
    let session = SessionId::random();
    let node = NodeId::random();
    let mut epochs = ConnectionEpochs::default();
    let host = MachineKey::from_book("fixture");
    let original = epochs.admit(host.clone(), node).unwrap();
    let replacement = epochs.admit(host.clone(), NodeId::random()).unwrap();
    let reconnected = epochs.admit(host, node).unwrap();
    shell.update_in(cx, |shell, window, cx| {
        submit_files(shell, &original, session, window, cx);
    });
    cx.run_until_parked();
    let [first]: [Arc<WithFiles>; 1] = submissions(&mut inbox)
        .try_into()
        .expect("one original send attempt");
    assert_eq!(first.connection, original);
    assert_eq!(first.attachments.len(), 2);
    cx.simulate_input("new draft typed while waiting");
    shell.update(cx, |shell, cx| {
        let problem = SubmitFailure::Target(Refusal::Changed.into());
        shell.receive_test_event(
            Event::Files(Answer::Submitted {
                prompt: Arc::clone(&first),
                result: Err(problem),
            }),
            cx,
        );
        assert!(shell.attachment_retry_admission(&first).is_none());
        publish_admission(shell, &replacement, cx);
    });
    cx.run_until_parked();
    let retry = cx.debug_bounds("attachment-retry-payload").unwrap();
    cx.simulate_click(retry.center(), Modifiers::none());
    cx.run_until_parked();
    assert!(submissions(&mut inbox).is_empty());

    shell.update(cx, |shell, cx| {
        publish_admission(shell, &reconnected, cx);
        shell.retry_attachment_submission(&Arc::new((*first).clone()), cx);
    });
    cx.run_until_parked();
    assert!(
        submissions(&mut inbox).is_empty(),
        "reconnect and stale callback never send"
    );
    let retry = cx.debug_bounds("attachment-retry-payload").unwrap();
    cx.simulate_click(retry.center(), Modifiers::none());
    cx.run_until_parked();

    let [attempt]: [Arc<WithFiles>; 1] = submissions(&mut inbox)
        .try_into()
        .expect("one explicit retry");
    assert!(!Arc::ptr_eq(&attempt, &first));
    assert_eq!(
        *attempt,
        WithFiles {
            connection: reconnected,
            ..(*first).clone()
        }
    );
    shell.update(cx, |shell, cx| {
        shell.retry_attachment_submission(&first, cx);
        shell.composer_submitted(first, Ok(Delivered::Started), cx);
        assert!(matches!(&shell.areas.composer.sends[&session].phase,
            Phase::Submitting(current) if Arc::ptr_eq(current, &attempt)));
        assert_eq!(
            shell.areas.session.composer.text(cx),
            "new draft typed while waiting"
        );
        assert_eq!(
            shell
                .areas
                .composer
                .drafts
                .text(DraftKey::Session { session }),
            "new draft typed while waiting"
        );
        shell.composer_submitted(Arc::clone(&attempt), Err(SubmitFailure::TimedOut), cx);
        shell.retry_attachment_submission(&attempt, cx);
    });
    cx.run_until_parked();
    assert!(cx.debug_bounds("attachment-retry-payload").is_none());
    assert!(submissions(&mut inbox).is_empty());
}
