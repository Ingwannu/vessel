//! User callbacks with real framed lookup/follow and disposable visit fixtures.

use super::*;
use crate::{areas::schedules::row::tests::listed_on, routes::Route, shell::language_tests};
use gpui::TestAppContext;
use vessel_app_link::{Event, sessions::Answer, testing::Scenario};
use vessel_app_view::{
    Machine, Reach,
    connection::{ConnectionContext, ConnectionEpochs, MachineKey},
    machine_book::Name,
    sessions::NavigationTarget,
};
use vessel_proto::{
    Call, HarnessKind, NodeId, Outcome, Reply, SessionId, SessionInfo, SessionMode, SessionSpec,
    automation::{RunList, RunOutcome, RunTrigger, ScheduleRun},
};

mod inspection;

fn runs(session: SessionId) -> RunList {
    let at = chrono::DateTime::UNIX_EPOCH;
    RunList {
        runs: vec![ScheduleRun {
            number: RunNumber::FIRST,
            due_at: at,
            at,
            trigger: RunTrigger::Due,
            outcome: RunOutcome::Started { session },
            archive: None,
            output: None,
        }],
    }
}

fn open_history(shell: &mut Shell, window: &mut Window, cx: &mut Context<'_, Shell>) -> Visit {
    let intent = shell.areas.schedules.data.rows[0].intent.clone().unwrap();
    open(shell, &intent, window, cx);
    shell.areas.schedules.ui.history.unwrap()
}

fn event<T>(scene: &mut Scenario, shell: &Shell, take: impl Fn(Event) -> Option<T>) -> T {
    for _ in 0..16 {
        if let Some(answer) = take(scene.event(shell.fixture_link()).unwrap()) {
            return answer;
        }
    }
    panic!("expected the history or navigation result in the fixture");
}

fn history_frame(
    scene: &mut Scenario,
    shell: &mut Shell,
    session: SessionId,
    cx: &mut Context<'_, Shell>,
) {
    assert!(matches!(
        scene.request(shell.fixture_link()).unwrap(),
        Call::ListRuns(_)
    ));
    scene
        .reply(
            shell.fixture_link(),
            Outcome::Ok(Reply::ListRuns(runs(session))),
        )
        .unwrap();
    let answer = event(scene, shell, |event| {
        let Event::Schedules(answer) = event else {
            return None;
        };
        Some(answer)
    });
    shell.schedules_answer(answer, cx);
}

fn chat_frame(scene: &mut Scenario, shell: &Shell, session: SessionId) -> Answer {
    assert!(matches!(
        scene.request(shell.fixture_link()).unwrap(),
        Call::GetSession(ask) if ask.session == session
    ));
    let spec = SessionSpec::new(
        HarnessKind::ClaudeCode,
        SessionMode::Structured {
            model: None,
            resume: None,
            options: Vec::new(),
        },
    );
    scene
        .reply(
            shell.fixture_link(),
            Outcome::Ok(Reply::GetSession(SessionInfo::new(
                session,
                spec,
                chrono::DateTime::UNIX_EPOCH,
            ))),
        )
        .unwrap();
    event(scene, shell, |event| {
        let Event::Sessions(answer) = event else {
            return None;
        };
        Some(answer)
    })
}

fn follow_frame(scene: &mut Scenario, shell: &Shell, session: SessionId) {
    // Conversation hydration and the first subscription use the same link.
    // The two passive reads may race the subscribe in either order.
    for _ in 0..3 {
        let call = scene.request(shell.fixture_link()).unwrap();
        if let Call::Subscribe(ask) = &call {
            assert_eq!(ask.session, session);
            assert_eq!(ask.from, vessel_proto::EventSeq::ZERO);
            return;
        }
        let read_session = if let Call::GetSession(ask) = &call {
            ask.session
        } else if let Call::GetConversation(ask) = &call {
            ask.session
        } else {
            panic!("unexpected frame {call:?}");
        };
        assert_eq!(read_session, session);
        scene
            .reply(
                shell.fixture_link(),
                Outcome::Err(vessel_proto::WireError::new(
                    vessel_proto::ErrorCode::Unsupported,
                    "passive read outside this fixture assertion",
                )),
            )
            .unwrap();
    }
    panic!("the original session was never followed");
}

#[gpui::test]
fn schedule_history_opens_off_list_chat_on_the_original_framed_link(cx: &mut TestAppContext) {
    language_tests::init(cx);
    let (link, mut scene) = Scenario::start(&Name::parse("original").unwrap()).unwrap();
    let context = scene.context();
    let (view, cx) = cx.add_window_view(move |window, cx| Shell::with_test_link(window, cx, link));
    view.update_in(cx, |shell, window, cx| {
        listed_on(shell, false, &context);
        assert!(shell.fleet.machines[0].sessions.is_empty());
        let session = SessionId::random();
        let visit = open_history(shell, window, cx);
        history_frame(&mut scene, shell, session, cx);
        let page = shell
            .areas
            .schedules
            .data
            .history_cache
            .as_ref()
            .unwrap()
            .as_ref()
            .unwrap();
        assert!(page.runs[0].link.is_some());

        open_run_session(shell, visit, RunNumber::FIRST, cx);
        assert_eq!(shell.areas.schedules.ui.history, Some(visit));
        assert_eq!(shell.route, Route::Schedules);
        let answer = chat_frame(&mut scene, shell, session);
        shell.sessions_navigation_answer(answer, cx);
        shell.settle_sessions(window, cx);
        assert_eq!(shell.route, Route::Session);
        assert!(shell.areas.schedules.ui.history.is_none());
        let opened = shell.areas.session.open.as_ref().unwrap();
        assert_eq!(opened.session, session);
        assert!(opened.binding.as_ref().unwrap().on_original_connection());
        follow_frame(&mut scene, shell, session);
    });
}

#[gpui::test]
fn schedule_history_retired_chat_keeps_its_id_and_has_no_alias_fallback(cx: &mut TestAppContext) {
    language_tests::init(cx);
    let (link, mut scene) = Scenario::start(&Name::parse("original").unwrap()).unwrap();
    let context = scene.context();
    let (view, cx) = cx.add_window_view(move |window, cx| Shell::with_test_link(window, cx, link));
    view.update_in(cx, |shell, window, cx| {
        listed_on(shell, false, &context);
        let session = SessionId::random();
        let visit = open_history(shell, window, cx);
        history_frame(&mut scene, shell, session, cx);
        open_run_session(shell, visit, RunNumber::FIRST, cx);
        let answer = chat_frame(&mut scene, shell, session);
        scene.retire(shell.fixture_link()).unwrap();
        shell.sessions_navigation_answer(answer, cx);
        shell.settle_sessions(window, cx);
        assert_eq!(
            shell.areas.schedules.ui.history_open_failure,
            Some(Failure::AdmissionUnavailable)
        );

        let alias = ConnectionEpochs::default()
            .admit(MachineKey::from_book("alternate"), context.node())
            .unwrap();
        let mut machine = Machine::unreachable("alternate".into(), "fixture");
        machine.reach = Reach::Online;
        machine.node = Some(alias.node());
        machine.connection_epoch = Some(alias.epoch());
        shell.fleet.machines = vec![machine];
        shell.schedules_retired(&context.tag(), cx);
        assert_eq!(shell.areas.schedules.ui.history, Some(visit));
        assert_eq!(shell.route, Route::Schedules);
        assert!(shell.areas.session.open.is_none());
        let page = shell
            .areas
            .schedules
            .data
            .history_cache
            .as_ref()
            .unwrap()
            .as_ref()
            .unwrap();
        assert!(
            page.runs[0]
                .session_label
                .as_deref()
                .unwrap()
                .contains(&session.to_string())
        );
        assert!(page.runs[0].link.is_none());
        assert_eq!(
            page.notice.as_ref().unwrap().label.as_ref(),
            shell.words.sessions().navigation_original_unavailable()
        );
        open_run_session(shell, visit, RunNumber::FIRST, cx);
        assert!(shell.areas.schedules.ui.history_open.is_none());
        assert_eq!(scene.transcript(shell.fixture_link()).unwrap().len(), 2);
    });
}

#[gpui::test]
fn schedule_history_dismissal_and_replacement_cancel_the_lookup(cx: &mut TestAppContext) {
    language_tests::init(cx);
    let (view, cx) = cx.add_window_view(Shell::without_io);
    view.update_in(cx, |_shell, window, cx| {
        let (mut shell, mut commands) = language_tests::with_commands(window, cx);
        let context: ConnectionContext = ConnectionEpochs::default()
            .admit(MachineKey::from_book("original"), NodeId::random())
            .unwrap();
        listed_on(&mut shell, false, &context);
        for replace in [false, true] {
            let session = SessionId::random();
            let visit = open_history(&mut shell, window, cx);
            let Command::Schedules(request) = commands.try_recv().unwrap() else {
                panic!("expected history");
            };
            assert!(
                shell
                    .areas
                    .schedules
                    .data
                    .history
                    .answered(&request, Ok(runs(session)))
            );
            open_run_session(&mut shell, visit, RunNumber::FIRST, cx);
            let Command::Sessions(mut ask) = commands.try_recv().unwrap() else {
                panic!("expected navigation");
            };
            assert_eq!(
                ask.target,
                NavigationTarget::Admitted {
                    context: context.clone(),
                    session
                }
            );
            let mut cancel = ask.cancel.take().unwrap();
            if replace {
                assert_ne!(open_history(&mut shell, window, cx), visit);
            } else {
                close(&mut shell, visit, window, cx);
            }
            assert_eq!(
                cancel.try_recv(),
                Err(tokio::sync::oneshot::error::TryRecvError::Closed)
            );
            shell.sessions_navigation_answer(ask.refused(Failure::AdmissionUnavailable), cx);
            open_run_session(&mut shell, visit, RunNumber::FIRST, cx);
            shell.settle_sessions(window, cx);
            assert!(shell.areas.session.open.is_none());
            assert!(shell.areas.schedules.ui.history_open_failure.is_none());
            if replace {
                assert!(matches!(
                    commands.try_recv().unwrap(),
                    Command::Schedules(_)
                ));
            }
            assert!(commands.try_recv().is_err());
        }
    });
}
