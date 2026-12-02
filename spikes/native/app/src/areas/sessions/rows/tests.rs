//! Exercise the history row's normal click through a synthetic authenticated peer.

use gpui::{ClipboardItem, Entity, Modifiers, TestAppContext, VisualTestContext};
use vessel_app_link::{Event, testing::Scenario};
use vessel_app_view::desktop::NavigationTarget;
use vessel_app_view::{Card, Machine, Reach, machine_book::Name};
use vessel_proto::{
    Call, HarnessKind, Outcome, Reply, SessionId, SessionInfo, SessionMode, SessionSpec,
};

use crate::routes::Route;
use crate::shell::{Shell, language_tests};

#[gpui::test]
fn history_row_copies_an_authenticated_session_link_without_opening_chat(cx: &mut TestAppContext) {
    language_tests::init(cx);
    let (link, mut scene) = Scenario::start(&Name::parse("fixture").unwrap()).unwrap();
    let context = scene.context();
    let info = session(SessionId::random());
    let id = info.id;
    let node = context.node();
    let (shell, cx) = cx.add_window_view(move |window, cx| {
        let mut shell = Shell::with_test_link(window, cx, link);
        let mut machine = Machine::unreachable("fixture".to_owned(), "unused");
        machine.node = Some(node);
        machine.connection_epoch = Some(context.epoch());
        machine.reach = Reach::Online;
        machine
            .sessions
            .push(Card::from_session(&machine.name, &info));
        shell.fleet.machines = vec![machine];
        shell.route = Route::Sessions;
        shell.loaded = true;
        shell
    });
    cx.simulate_resize(gpui::size(gpui::px(1120.0), gpui::px(740.0)));
    cx.write_to_clipboard(ClipboardItem::new_string("existing".to_owned()));

    copy_from_row(&shell, cx, &mut scene, id, session(SessionId::random()));
    assert_eq!(clipboard(cx).as_deref(), Some("existing"));

    copy_from_row(&shell, cx, &mut scene, id, session(id));
    assert_eq!(
        clipboard(cx),
        Some(NavigationTarget::Session { node, session: id }.to_url())
    );
    shell.read_with(cx, |shell, _| {
        assert_eq!(shell.route, Route::Sessions);
        assert!(shell.areas.session.open.is_none());
        let calls = scene.transcript(shell.fixture_link()).unwrap();
        assert_eq!(calls.len(), 2);
        assert!(calls.iter().all(|call| matches!(call, Call::GetSession(_))));
        scene.close(shell.fixture_link()).unwrap();
    });
}

fn copy_from_row(
    shell: &Entity<Shell>,
    cx: &mut VisualTestContext,
    scene: &mut Scenario,
    id: SessionId,
    returned: SessionInfo,
) {
    cx.run_until_parked();
    let at = cx
        .debug_bounds("session-history-copy-link")
        .unwrap()
        .center();
    cx.simulate_click(at, Modifiers::none());
    cx.run_until_parked();
    shell.update(cx, |shell, cx| {
        assert!(matches!(
            scene.request(shell.fixture_link()).unwrap(),
            Call::GetSession(ask) if ask.session == id
        ));
        scene
            .reply(
                shell.fixture_link(),
                Outcome::Ok(Reply::GetSession(returned)),
            )
            .unwrap();
        let Event::Sessions(answer) = scene.event(shell.fixture_link()).unwrap() else {
            panic!("expected the correlated session lookup");
        };
        shell.sessions_navigation_answer(answer, cx);
    });
}

fn clipboard(cx: &mut VisualTestContext) -> Option<String> {
    cx.read_from_clipboard().and_then(|item| item.text())
}

fn session(id: SessionId) -> SessionInfo {
    let spec = SessionSpec::new(
        HarnessKind::Codex,
        SessionMode::Structured {
            model: None,
            resume: None,
            options: Vec::new(),
        },
    );
    let at = chrono::DateTime::UNIX_EPOCH;
    let mut info = SessionInfo::new(id, spec, at);
    info.title = Some("Archived fixture".parse().unwrap());
    info.marks.archived_at = Some(at);
    info
}
