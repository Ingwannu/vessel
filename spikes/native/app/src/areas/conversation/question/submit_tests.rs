//! Use the dock's real editor and keys while inspecting the existing Link command.

use super::{
    Context, Question, QuestionAnswer, QuestionId, SessionPlace, Shell, Window, waiting_at,
};
use crate::{areas::session::Open, shell::language_tests};
use gpui::TestAppContext;
use vessel_app_link::{Act, ActAnswer, ActFailed, ActKind, Command, Event, Link, sessions::Access};
use vessel_app_view::layout::{HostAlias, LayoutKey, OpenIntent, Placement, Target};
use vessel_app_view::{
    Machine,
    connection::{ConnectionEpochs, MachineKey},
    machine_book::Name,
    sessions::SessionAddress,
};
use vessel_proto::conversation::{AnswerValue, FieldKind, QuestionField};
use vessel_proto::{AgentEvent, ErrorCode, EventRecord, EventSeq, NodeId, SessionEvent, SessionId};

fn open(
    shell: &mut Shell,
    session: SessionId,
    window: &mut Window,
    cx: &mut Context<'_, Shell>,
) -> SessionAddress {
    window.activate_window();
    let host = Name::parse("fixture").unwrap();
    let context = ConnectionEpochs::default()
        .admit(MachineKey::from_book(host.as_str()), NodeId::random())
        .unwrap();
    let mut machine = Machine::unreachable(host.as_str().to_owned(), "fixture");
    machine.node = Some(context.node());
    machine.connection_epoch = Some(context.epoch());
    shell.fleet.machines = vec![machine];
    shell.open_session(
        Open {
            machine: host.as_str().to_owned(),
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
    let address = SessionAddress {
        node: context.node(),
        session,
    };
    assert_eq!(shell.opened_session_address(&host, session), Some(address));
    let _tab = shell
        .layout_open_target(
            &LayoutKey::Session {
                machine: HostAlias::parse(host.as_str()).unwrap(),
                session,
            },
            Target::Agent(session),
            OpenIntent::Reveal,
            Placement::Focused,
            window,
            cx,
        )
        .unwrap();
    shell.areas.session.composer.focus(window, cx);
    address
}

fn show_question(
    shell: &mut Shell,
    session: SessionId,
    id: QuestionId,
    cx: &mut Context<'_, Shell>,
) {
    let record = EventRecord {
        seq: EventSeq::ZERO,
        at: chrono::DateTime::UNIX_EPOCH,
        event: SessionEvent::Agent {
            event: AgentEvent::QuestionAsked(Question {
                id,
                message: "Which target?".to_owned(),
                tool_call: None,
                fields: vec![QuestionField {
                    name: "target".parse().unwrap(),
                    title: None,
                    description: None,
                    required: true,
                    kind: FieldKind::Text {
                        min_length: None,
                        max_length: None,
                        format: None,
                        pattern: None,
                        default: None,
                    },
                }],
            }),
        },
    };
    // Folding alone does not schedule the dock's frame and deferred editor.
    shell.receive_test_event(
        Event::Records {
            session,
            records: vec![record],
        },
        cx,
    );
    assert_eq!(
        waiting_at::<SessionPlace>(shell).map(|question| question.id),
        Some(id)
    );
}

fn assert_answer(command: Command, session: SessionId, id: QuestionId, text: &str) {
    let Command::Act {
        machine,
        session: destination,
        act: Act::Answer(ticket, QuestionAnswer::Accept { values }),
    } = command
    else {
        panic!("expected the structured answer command, got {command:?}");
    };
    assert_eq!(machine, "fixture");
    assert_eq!((destination, ticket), (session, id));
    assert_eq!(
        values.values().next(),
        Some(&AnswerValue::Text(text.to_owned()))
    );
    assert_eq!(values.len(), 1);
}

#[gpui::test]
fn question_enter_keeps_the_composer_draft_and_retries_only_the_current_ticket(
    cx: &mut TestAppContext,
) {
    language_tests::init(cx);
    let (link, mut inbox) = Link::detached(32).unwrap();
    let (shell, cx) = cx.add_window_view(move |window, cx| Shell::with_test_link(window, cx, link));
    let session = SessionId::random();
    let id = QuestionId::random();
    let address = shell.update_in(cx, |shell, window, cx| open(shell, session, window, cx));
    cx.run_until_parked();
    let follows = std::iter::from_fn(|| inbox.try_recv().ok())
        .filter(|command| {
            matches!(command, Command::SessionAccess(Access::Follow(binding))
                if binding.host.as_str() == "fixture" && binding.address == address)
        })
        .count();
    assert_eq!(follows, 1);
    cx.simulate_input("ordinary unsent draft");
    shell.update(cx, |shell, cx| show_question(shell, session, id, cx));
    cx.run_until_parked();
    let source = shell.update_in(cx, |shell, window, cx| {
        let wrong_source = shell.areas.session.composer.id();
        let form = shell
            .areas
            .conversation
            .answering
            .as_ref()
            .expect("the session dock should render the waiting question");
        let (source, pending) = form.request_source(id).expect("rendered question ticket");
        assert_ne!(source, wrong_source);
        assert!(!pending);
        let drafts = form.drafts.clone();
        shell.question_typed::<SessionPlace>(wrong_source, "another field".to_owned(), cx);
        let form = shell.areas.conversation.answering.as_ref().unwrap();
        assert_eq!(form.drafts, drafts);
        assert!(form.field.text(cx).is_empty());
        form.field.focus(window, cx);
        source
    });
    cx.simulate_input("first answer");
    cx.simulate_keystrokes("enter enter");
    cx.run_until_parked();
    assert_answer(inbox.try_recv().unwrap(), session, id, "first answer");
    assert!(
        inbox.try_recv().is_err(),
        "the Enter repeat sent no second command"
    );
    shell.update_in(cx, |shell, window, cx| {
        let composer = &shell.areas.session.composer;
        assert_eq!(composer.text(cx), "ordinary unsent draft");
        composer.focus(window, cx);
        composer.select_all(window, cx);
    });
    cx.simulate_input("ordinary draft edited while waiting");
    let refusal = |ticket| ActAnswer {
        terminal: None,
        machine: "fixture".to_owned(),
        session,
        kind: ActKind::Answer(ticket),
        result: Err(ActFailed {
            code: Some(ErrorCode::InvalidRequest),
            message: "fixture refusal".to_owned(),
        }),
    };
    shell.update_in(cx, |shell, window, cx| {
        shell.receive_test_event(Event::Acted(refusal(QuestionId::random())), cx);
        let form = shell.areas.conversation.answering.as_ref().unwrap();
        assert!(form.pending(id));
        assert_eq!(form.request_source(id), Some((source, true)));
        assert!(!form.field.composer_is_editable(cx));
        shell.receive_test_event(Event::Acted(refusal(id)), cx);
        let form = shell.areas.conversation.answering.as_ref().unwrap();
        assert_eq!(form.request_source(id), Some((source, false)));
        assert_eq!(form.field.text(cx), "first answer");
        assert!(form.field.composer_is_editable(cx));
        form.field.focus(window, cx);
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert_answer(inbox.try_recv().unwrap(), session, id, "first answer");
    assert!(inbox.try_recv().is_err());
    shell.read_with(cx, |shell, cx| {
        assert_eq!(
            shell.areas.session.composer.text(cx),
            "ordinary draft edited while waiting"
        );
    });
}
