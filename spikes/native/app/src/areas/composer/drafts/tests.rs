//! Real arrow input and session opens against synthetic conversation records.

use super::*;
use crate::areas::session::Open;
use crate::shell::language_tests;
use gpui::TestAppContext;
use vessel_app_view::layout::{HostAlias, LayoutKey, OpenIntent, Placement, Target};
use vessel_proto::{AgentEvent, ContentBlock, EventRecord, EventSeq, SessionEvent, StopReason};

const HOST: &str = "fixture";
const RECALLED: &str = "first line\n둘째 줄";

fn open(shell: &mut Shell, session: SessionId, window: &mut Window, cx: &mut Context<'_, Shell>) {
    shell.open_session(
        Open {
            machine: HOST.to_owned(),
            session,
            title: "fixture session".to_owned(),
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
                machine: HostAlias::parse(HOST).unwrap(),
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

fn history() -> [EventRecord; 4] {
    let start = |text: &str| AgentEvent::TurnStarted {
        content: vec![ContentBlock::Text {
            text: text.to_owned(),
        }],
    };
    let end = || AgentEvent::TurnEnded {
        reason: StopReason::EndTurn,
        usage: None,
        point: None,
    };
    let record = |seq, event| EventRecord {
        seq: EventSeq::new(seq),
        at: chrono::DateTime::UNIX_EPOCH,
        event: SessionEvent::Agent { event },
    };
    [
        record(0, start("older prompt")),
        record(1, end()),
        record(2, start(RECALLED)),
        record(3, end()),
    ]
}

#[gpui::test]
fn session_switch_keeps_typed_drafts_and_discards_unedited_history_preview(
    cx: &mut TestAppContext,
) {
    language_tests::init(cx);
    let (shell, cx) = cx.add_window_view(Shell::without_io);
    let first = SessionId::random();
    let second = SessionId::random();
    shell.update_in(cx, |shell, window, cx| {
        window.activate_window();
        open(shell, second, window, cx);
    });
    cx.run_until_parked();
    cx.simulate_input("unsent second draft");
    shell.update_in(cx, |shell, window, cx| {
        open(shell, first, window, cx);
        shell.conversation_records(&first, &history(), cx);
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("up");
    shell.read_with(cx, |shell, cx| {
        let field = &shell.areas.session.composer;
        assert_eq!(field.text(cx), RECALLED);
        assert_eq!(field.caret(cx), RECALLED.len());
    });
    cx.simulate_keystrokes("up");
    shell.read_with(cx, |shell, cx| {
        let field = &shell.areas.session.composer;
        assert_eq!(
            field.text(cx),
            RECALLED,
            "Up within the recalled message moves the caret"
        );
        assert!(field.caret(cx) <= "first line".len());
    });
    cx.simulate_keystrokes("down down");
    shell.read_with(cx, |shell, cx| {
        assert!(shell.areas.session.composer.text(cx).is_empty());
    });
    cx.simulate_keystrokes("up");
    shell.update_in(cx, |shell, window, cx| {
        assert_eq!(shell.areas.session.composer.text(cx), RECALLED);
        open(shell, second, window, cx);
        assert_eq!(shell.areas.session.composer.text(cx), "unsent second draft");
        assert_eq!(
            shell
                .areas
                .composer
                .drafts
                .text(DraftKey::Session { session: first }),
            ""
        );
        open(shell, first, window, cx);
        assert!(shell.areas.session.composer.text(cx).is_empty());
    });
}
