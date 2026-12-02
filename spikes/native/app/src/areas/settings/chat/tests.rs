//! Drive the Chat switch through the mounted timeline and a synthetic restart.

use gpui::{Modifiers, TestAppContext, VisualTestContext, px, size};
use vessel_app_link::{Command, Event, Link};
use vessel_app_view::prefs::ConversationDisplay;
use vessel_app_view::settings::Section;
use vessel_proto::{
    AgentEvent, ContentBlock, EventRecord, EventSeq, SessionEvent, SessionId, StopReason, ToolCall,
    ToolCallId, ToolCallStatus, ToolKind,
};

use crate::areas::conversation::Seat;
use crate::areas::session::Open;
use crate::routes::Route;
use crate::shell::{Shell, language_tests};
use vessel_app_kit::ui::{Context, Window};

#[gpui::test]
fn reasoning_setting_redraws_the_chat_and_is_applied_on_reopen(cx: &mut TestAppContext) {
    language_tests::init(cx);
    let (link, mut commands) = Link::detached(64).unwrap();
    let (shell, window_cx) = cx.add_window_view(move |window, cx| {
        let mut shell = Shell::with_test_link(window, cx, link);
        show_chat(&mut shell, window, cx);
        shell
    });
    window_cx.simulate_resize(size(px(1280.0), px(900.0)));
    draw(window_cx);
    assert_reasoning(window_cx, false, false);
    shell.update(window_cx, |shell, cx| {
        shell.toggle_entry(&Seat::SESSION, 0, cx);
    });
    draw(window_cx);
    assert_reasoning(window_cx, true, false);

    shell.update_in(window_cx, |shell, window, cx| {
        window.activate_window();
        shell.open_settings(Some(Section::Chat), window, cx);
    });
    draw(window_cx);
    while commands.try_recv().is_ok() {}
    let switch = window_cx
        .debug_bounds("chat-expand-reasoning")
        .unwrap()
        .center();
    window_cx.simulate_click(switch, Modifiers::none());
    draw(window_cx);
    let kept = std::iter::from_fn(|| commands.try_recv().ok())
        .find_map(|command| {
            if let Command::SavePrefs(prefs) = command {
                Some(prefs)
            } else {
                None
            }
        })
        .unwrap();
    assert!(kept.settings.appearance.auto_expand_reasoning);
    shell.update_in(window_cx, |shell, window, cx| {
        shell.settings_back(false, window, cx);
    });
    draw(window_cx);
    assert_reasoning(window_cx, true, true);
    shell.update(window_cx, |shell, cx| {
        shell.toggle_entry(&Seat::SESSION, 0, cx);
    });
    draw(window_cx);
    assert_reasoning(window_cx, false, true);

    let (_shell, reopened) = cx.add_window_view(move |window, cx| {
        let mut shell = Shell::without_io(window, cx);
        shell.prefs = *kept;
        show_chat(&mut shell, window, cx);
        shell
    });
    reopened.simulate_resize(size(px(1280.0), px(900.0)));
    draw(reopened);
    assert_reasoning(reopened, true, true);
}

fn show_chat(shell: &mut Shell, window: &mut Window, cx: &mut Context<'_, Shell>) {
    let session = open_chat(shell, window, cx);
    let area = &mut shell.areas.conversation;
    assert!(area.take(
        &session,
        &[
            record(
                1,
                AgentEvent::ThoughtChunk {
                    content: text("First reasoning")
                }
            ),
            record(
                2,
                AgentEvent::MessageChunk {
                    content: text("Reply")
                }
            ),
            record(
                3,
                AgentEvent::ThoughtChunk {
                    content: text("Second reasoning")
                }
            ),
        ]
    ));
}

fn open_chat(shell: &mut Shell, window: &mut Window, cx: &mut Context<'_, Shell>) -> SessionId {
    crate::areas::settings::start(shell, window, cx);
    let session = SessionId::random();
    shell.areas.session.open = Some(Open {
        machine: "fixture".to_owned(),
        session,
        title: "Reasoning fixture".to_owned(),
        agent: "fixture".to_owned(),
        structured: true,
        live: true,
        archived_at: None,
        binding: None,
    });
    shell.route = Route::Session;
    shell.areas.conversation.open("fixture", session);
    session
}

fn text(value: &str) -> ContentBlock {
    ContentBlock::Text {
        text: value.to_owned(),
    }
}

#[gpui::test]
fn chat_display_select_changes_the_live_transcript_and_turns_can_reopen(cx: &mut TestAppContext) {
    language_tests::init(cx);
    let (link, mut commands) = Link::detached(64).unwrap();
    let (shell, visual) = cx.add_window_view(move |window, cx| {
        let mut shell = Shell::with_test_link(window, cx, link);
        let session = open_chat(&mut shell, window, cx);
        assert!(shell.areas.conversation.take(&session, &structured_turns()));
        shell
    });
    visual.simulate_resize(size(px(1280.0), px(900.0)));
    draw(visual);
    assert!(
        visual.debug_bounds("collapsed-turn-0").is_some(),
        "new default"
    );

    for (choice, display) in ConversationDisplay::ALL.into_iter().enumerate() {
        shell.update_in(visual, |shell, window, cx| {
            window.activate_window();
            shell.open_settings(Some(Section::Chat), window, cx);
        });
        draw(visual);
        click(visual, "settings-chat-display");
        for _ in 0..=choice {
            visual.simulate_keystrokes("down");
        }
        visual.simulate_keystrokes("enter");
        draw(visual);
        let saved = std::iter::from_fn(|| commands.try_recv().ok()).find_map(|command| {
            if let Command::SavePrefs(prefs) = command {
                Some(prefs.settings.appearance.conversation)
            } else {
                None
            }
        });
        assert_eq!(saved, Some(display));
        shell.update_in(visual, |shell, window, cx| {
            shell.settings_back(false, window, cx);
        });
        draw(visual);
        assert_display(visual, display);
    }

    shell.read_with(visual, |shell, _| {
        assert!(!shows_entry(shell, 2), "intermediate message folds");
        assert!(shows_entry(shell, 5), "the final reply stays");
        assert!(shows_entry(shell, 8), "current turn remains live");
    });
    click(visual, "collapsed-turn-0");
    shell.read_with(visual, |shell, _| {
        assert!(shows_entry(shell, 1) && shows_entry(shell, 2) && shows_entry(shell, 3));
    });
    assert!(
        visual.debug_bounds("run-3").is_none(),
        "opened turns reveal raw work"
    );
    click(visual, "collapsed-turn-0");
    shell.read_with(visual, |shell, _| assert!(!shows_entry(shell, 2)));

    // Anchor the virtual list to the second prompt while it is still live.
    // The first turn's disclosure changes row heights and can leave it offscreen.
    shell.update(visual, |shell, cx| {
        shell.conversation_reveal(EventSeq::new(8), cx);
    });
    draw(visual);
    assert!(visual.debug_bounds("collapsed-turn-7").is_none());

    shell.update(visual, |shell, cx| {
        let session = shell.areas.session.open.as_ref().unwrap().session;
        // The event dispatcher schedules the frame after folding the records.
        shell.receive_test_event(
            Event::Records {
                session,
                records: vec![record(12, turn_end())],
            },
            cx,
        );
    });
    draw(visual);
    assert!(
        visual.debug_bounds("collapsed-turn-7").is_some(),
        "the visible live turn gains its own disclosure when the finish arrives"
    );
    shell.read_with(visual, |shell, _| {
        assert_eq!(shell.areas.conversation.timeline.next(), EventSeq::new(13));
        assert!(shows_entry(shell, 7), "the second prompt stays");
        assert!(!shows_entry(shell, 8), "the live update now folds");
        assert!(shows_entry(shell, 10), "the final reply stays");
    });
}

fn shows_entry(shell: &Shell, index: usize) -> bool {
    let rows = &shell.areas.conversation.rows;
    (0..rows.len()).any(|row| rows.entry(row) == Some(index))
}

fn assert_display(cx: &mut VisualTestContext, display: ConversationDisplay) {
    assert_eq!(
        cx.debug_bounds("collapsed-turn-0").is_some(),
        display == ConversationDisplay::CollapseTurns
    );
    assert_eq!(
        cx.debug_bounds("run-1").is_some(),
        display == ConversationDisplay::CollapseTools
    );
}

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let point = cx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} must be drawn"))
        .center();
    cx.simulate_click(point, Modifiers::none());
    draw(cx);
}

fn structured_turns() -> [EventRecord; 11] {
    let start = |prompt: &str| AgentEvent::TurnStarted {
        content: vec![text(prompt)],
    };
    let tool = |id: &str| {
        AgentEvent::ToolCall(ToolCall {
            id: ToolCallId::new(id),
            title: "Read fixture".to_owned(),
            kind: ToolKind::Read,
            status: ToolCallStatus::Completed,
            content: Vec::new(),
            locations: Vec::new(),
            raw_input: None,
        })
    };
    [
        record(1, start("First prompt")),
        record(2, tool("first-read")),
        record(
            3,
            AgentEvent::MessageChunk {
                content: text("Working update"),
            },
        ),
        record(4, tool("second-read")),
        record(
            5,
            AgentEvent::ThoughtChunk {
                content: text("Reasoning"),
            },
        ),
        record(
            6,
            AgentEvent::MessageChunk {
                content: text("Final answer"),
            },
        ),
        record(7, turn_end()),
        record(8, start("New prompt")),
        record(
            9,
            AgentEvent::MessageChunk {
                content: text("Live work update"),
            },
        ),
        record(10, tool("third-read")),
        record(
            11,
            AgentEvent::MessageChunk {
                content: text("Live answer"),
            },
        ),
    ]
}

fn turn_end() -> AgentEvent {
    AgentEvent::TurnEnded {
        reason: StopReason::EndTurn,
        usage: None,
        point: None,
    }
}

fn record(seq: u64, event: AgentEvent) -> EventRecord {
    EventRecord {
        seq: EventSeq::new(seq),
        at: chrono::DateTime::UNIX_EPOCH,
        event: SessionEvent::Agent { event },
    }
}

fn assert_reasoning(cx: &mut VisualTestContext, first: bool, second: bool) {
    assert_eq!(
        cx.debug_bounds("conversation-reasoning-body-0").is_some(),
        first
    );
    assert_eq!(
        cx.debug_bounds("conversation-reasoning-body-2").is_some(),
        second
    );
}

fn draw(cx: &mut VisualTestContext) {
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.run_until_parked();
}
