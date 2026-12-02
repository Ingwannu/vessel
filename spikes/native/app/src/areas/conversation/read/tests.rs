//! The read of the session shown, on a machine that admits ADR 0089's
//! protocol, goes as one `inbox.read` and no `session.mark`; below it the
//! read mark stays (app review of claims row 4, note 1). A second check
//! inside the same second sends nothing more.

use gpui::TestAppContext;
use vessel_app_link::{Act, Command, Link};
use vessel_app_view::{Fleet, Machine, Reach};
use vessel_proto::notifications::ATTENTION_NOTIFICATIONS_PROTOCOL;
use vessel_proto::{
    EventRecord, EventSeq, HarnessKind, Mark, SessionEvent, SessionId, SessionInfo, SessionMode,
    SessionSpec,
};

use crate::areas::conversation::area::Shown;
use crate::shell::{Shell, language_tests};

/// The session as the node describes it, unread.
fn unread(session: SessionId) -> SessionInfo {
    let spec = SessionSpec::new(
        HarnessKind::ClaudeCode,
        SessionMode::Structured {
            model: None,
            resume: None,
            options: Vec::new(),
        },
    );
    let mut info = SessionInfo::new(session, spec, chrono::DateTime::UNIX_EPOCH);
    info.marks.unread = true;
    info
}

#[gpui::test]
fn a_read_on_a_claiming_machine_is_one_inbox_read_and_no_mark(cx: &mut TestAppContext) {
    language_tests::init(cx);
    let (link, mut sent) = Link::detached(16).unwrap();
    let (shell, cx) = cx.add_window_view(move |window, cx| Shell::with_test_link(window, cx, link));
    cx.run_until_parked();
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    while sent.try_recv().is_ok() {}
    let session = SessionId::random();
    shell.update_in(cx, |shell, window, cx| {
        assert!(
            window.is_window_active(),
            "the read needs the window in front"
        );
        shell.fleet = Fleet {
            machines: vec![Machine {
                connection_epoch: None,
                node: None,
                name: "lab".to_owned(),
                reach: Reach::Online,
                sessions: Vec::new(),
                agents: Vec::new(),
                protocol: Some(vessel_proto::PROTOCOL_VERSION),
                version: None,
            }],
            read_at: None,
        };
        let area = &mut shell.areas.conversation;
        area.shown = Some(Shown {
            machine: "lab".to_owned(),
            session,
        });
        area.info = Some(Box::new(unread(session)));
        let _change = area.timeline.apply(&[EventRecord {
            seq: EventSeq::new(0),
            at: "2026-11-21T09:00:00Z".parse().unwrap(),
            event: SessionEvent::Forked {
                from: SessionId::random(),
                after: None,
            },
        }]);
        shell.conversation_read(window, cx);
        shell.conversation_read(window, cx);
    });
    let (mut inbox, mut marks) = (Vec::new(), 0_usize);
    while let Ok(command) = sent.try_recv() {
        if matches!(
            command,
            Command::Act {
                act: Act::Mark(Mark::Read { .. }),
                ..
            }
        ) {
            marks = marks.saturating_add(1);
        }
        if let Command::ReadInbox(read) = command {
            inbox.push((read.machine, read.session, read.through));
        }
    }
    if ATTENTION_NOTIFICATIONS_PROTOCOL.is_some() {
        assert_eq!(inbox, vec![("lab".to_owned(), session, EventSeq::new(1))]);
        assert_eq!(marks, 0, "no session.mark beside the inbox read");
    } else {
        assert!(inbox.is_empty(), "no machine admits claims yet");
        assert_eq!(marks, 1, "the read mark stays");
    }
}

#[gpui::test]
fn attention_arriving_while_viewed_survives_focus_entry_until_the_prompt(cx: &mut TestAppContext) {
    use crate::areas::session::Open;
    use crate::routes::Route;
    use vessel_app_view::layout::{HostAlias, LayoutKey, OpenIntent, Placement, Target};

    language_tests::init(cx);
    let (link, mut commands) = Link::detached(32).unwrap();
    let (entity, cx) =
        cx.add_window_view(move |window, cx| Shell::with_test_link(window, cx, link));
    cx.run_until_parked();
    // GPUI's test platform delivers activation from its foreground executor.
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    let session = SessionId::random();
    entity.update_in(cx, |shell, window, cx| {
        shell.route = Route::Session;
        shell.areas.session.open = Some(Open {
            machine: "lab".to_owned(),
            session,
            title: String::new(),
            agent: String::new(),
            structured: true,
            live: true,
            archived_at: None,
            binding: None,
        });
        let key = LayoutKey::Session {
            machine: HostAlias::parse("lab").unwrap(),
            session,
        };
        let _ = shell
            .layout_open_target(
                &key,
                Target::Agent(session),
                OpenIntent::New,
                Placement::Focused,
                window,
                cx,
            )
            .unwrap();
        while commands.try_recv().is_ok() {}

        let area = &mut shell.areas.conversation;
        area.shown = Some(Shown {
            machine: "lab".to_owned(),
            session,
        });
        let mut info = unread(session);
        info.marks.unread = false;
        area.info = Some(Box::new(info));
        drop(area.timeline.apply(&[EventRecord {
            seq: EventSeq::ZERO,
            at: chrono::DateTime::UNIX_EPOCH,
            event: SessionEvent::Forked {
                from: SessionId::random(),
                after: None,
            },
        }]));
        assert_eq!(area.timeline.next(), EventSeq::new(1));
        area.observe_read_focus(true);
        area.info.as_mut().unwrap().marks.unread = true;
        area.observe_read_focus(true);
        assert!(area.read.focus.get().deferred);
        area.observe_read_focus(false);
        assert!(shell.conversation_is_front(window));
        shell.conversation_read(window, cx);
        assert!(commands.try_recv().is_err());

        shell.submit_prompt("Acknowledge and continue".to_owned(), window, cx);
        let first = commands
            .try_recv()
            .expect("expected a read mark before the prompt");
        assert!(
            matches!(
                &first,
                Command::Act { machine, session: addressed, act: Act::Mark(Mark::Read { through }) }
                    if machine == "lab" && *addressed == session && *through == EventSeq::new(1)
            ),
            "unexpected first command: {}",
            read_command_summary(&first)
        );
        let second = commands
            .try_recv()
            .expect("expected the prompt after the read mark");
        assert!(
            matches!(
                &second,
                Command::Prompt { machine, session: addressed, .. }
                    if machine == "lab" && *addressed == session
            ),
            "unexpected second command: {}",
            read_command_summary(&second)
        );
    });
}

fn read_command_summary(command: &Command) -> String {
    // Deliberately leave the prompt payload out of diagnostics.
    if let Command::Act {
        machine,
        session,
        act: Act::Mark(Mark::Read { through }),
    } = command
    {
        format!("session.mark {machine}/{session} through {through}")
    } else if let Command::ReadInbox(read) = command {
        format!(
            "inbox.read {}/{} through {}",
            read.machine, read.session, read.through
        )
    } else if let Command::Prompt {
        machine, session, ..
    } = command
    {
        format!("prompt {machine}/{session}")
    } else {
        format!("command variant {:?}", std::mem::discriminant(command))
    }
}
