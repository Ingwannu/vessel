//! The rendered retry button uses the failed sent-image key over a detached link.
use crate::{
    areas::session::Open,
    shell::{Shell, language_tests},
};
use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext, px, size};
use std::sync::Arc;
use vessel_app_kit::ui::{Context, Window};
use vessel_app_link::{
    Command, Link,
    attachments::{Answer, Files},
};
use vessel_app_view::{
    Machine, Reach,
    composer::sent::{Picture, Sent},
    connection::{ConnectionContext, ConnectionEpochs, MachineKey},
    layout::{HostAlias, LayoutKey, OpenIntent, Placement, Target},
};
use vessel_proto::{AttachmentId, AttachmentKind, AttachmentRef, NodeId, SessionId};

fn publish(shell: &mut Shell, context: &ConnectionContext, cx: &mut Context<'_, Shell>) {
    shell.fleet.machines = vec![Machine {
        node: Some(context.node()),
        connection_epoch: Some(context.epoch()),
        reach: Reach::Online,
        ..Machine::unreachable(context.machine().as_str().to_owned(), "fixture")
    }];
    cx.notify();
}

fn open_chat(
    shell: &mut Shell,
    connection: &ConnectionContext,
    session: SessionId,
    window: &mut Window,
    cx: &mut Context<'_, Shell>,
) {
    window.activate_window();
    publish(shell, connection, cx);
    let host = connection.machine().as_str();
    shell.open_session(
        Open {
            machine: host.to_owned(),
            session,
            title: "Image fixture".to_owned(),
            agent: "Fixture".to_owned(),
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
}

fn open_image(shell: &mut Shell, sent: &Sent, window: &mut Window, cx: &mut Context<'_, Shell>) {
    shell.open_sent_image(
        sent.clone(),
        AttachmentRef {
            id: sent.attachment,
            name: "fixture.png".parse().unwrap(),
            mime: "image/png".parse().unwrap(),
            kind: AttachmentKind::Image,
            size: 100,
        },
        window,
        cx,
    );
}

fn fail_opening_read(
    view: &Entity<Shell>,
    cx: &mut VisualTestContext,
    inbox: &mut tokio::sync::mpsc::Receiver<Command>,
    sent: &Sent,
) {
    // Opening an image can reacquire its bytes. Fail that actual read so the
    // fixture observes a failure while the same lightbox remains open.
    cx.run_until_parked();
    assert_eq!(reads(inbox), vec![sent.clone()]);
    assert!(cx.debug_bounds("attachment-image-retry").is_none());
    view.update(cx, |shell, cx| {
        shell.composer_answered(
            Answer::Read {
                sent: sent.clone(),
                bytes: None,
            },
            cx,
        );
    });
    cx.run_until_parked();
    assert!(reads(inbox).is_empty());
}

fn reads(inbox: &mut tokio::sync::mpsc::Receiver<Command>) -> Vec<Sent> {
    std::iter::from_fn(|| inbox.try_recv().ok())
        .filter_map(|command| {
            if let Command::Files(Files::Read(sent)) = command {
                Some(sent)
            } else {
                None
            }
        })
        .collect()
}

#[gpui::test]
fn lightbox_retry_reads_only_the_same_admitted_sent_image(cx: &mut TestAppContext) {
    language_tests::init(cx);
    let (link, mut inbox) = Link::detached(24).unwrap();
    let (view, cx) = cx.add_window_view(move |window, cx| Shell::with_test_link(window, cx, link));
    cx.simulate_resize(size(px(1280.0), px(900.0)));
    let mut epochs = ConnectionEpochs::default();
    let machine = MachineKey::from_book("fixture");
    let sent = Sent {
        connection: epochs.admit(machine.clone(), NodeId::random()).unwrap(),
        session: SessionId::random(),
        attachment: AttachmentId::random(),
    };
    view.update_in(cx, |shell, window, cx| {
        open_chat(shell, &sent.connection, sent.session, window, cx);
        open_image(shell, &sent, window, cx);
    });
    fail_opening_read(&view, cx, &mut inbox, &sent);
    let button = cx
        .debug_bounds("attachment-image-retry")
        .expect("failed read has a retry");
    cx.simulate_click(button.center(), Modifiers::none());
    cx.run_until_parked();
    assert_eq!(reads(&mut inbox), vec![sent.clone()]);
    assert!(cx.debug_bounds("attachment-image-retry").is_none());
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert!(reads(&mut inbox).is_empty());

    let sibling = Sent {
        attachment: AttachmentId::random(),
        ..sent.clone()
    };
    view.update(cx, |shell, cx| {
        assert!(shell.areas.composer.lightbox.is_open());
        let bytes: Arc<[u8]> =
            Arc::from(include_bytes!("../../files/select/clipboard.png").as_slice());
        shell.composer_answered(
            Answer::Read {
                sent: sent.clone(),
                bytes: Some(Arc::clone(&bytes)),
            },
            cx,
        );
        assert_eq!(
            shell.areas.composer.sent.borrow_mut().ask(&sent),
            Picture::Ready(bytes)
        );
    });
    cx.run_until_parked();
    view.read_with(cx, |shell, _| {
        assert!(shell.areas.composer.lightbox.viewport.is_some());
    });
    view.update_in(cx, |shell, window, cx| {
        open_image(shell, &sibling, window, cx);
    });
    fail_opening_read(&view, cx, &mut inbox, &sibling);
    assert!(cx.debug_bounds("attachment-image-retry").is_some());
    let replacement = epochs.admit(machine, NodeId::random()).unwrap();
    view.update(cx, |shell, cx| {
        publish(shell, &replacement, cx);
        shell.retry_sent_image(&sibling, cx);
    });
    cx.run_until_parked();
    assert!(cx.debug_bounds("attachment-image-retry").is_none());
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert!(
        reads(&mut inbox).is_empty(),
        "the replaced alias receives no retry"
    );
}
