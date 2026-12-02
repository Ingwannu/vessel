use gpui::{
    AppContext as _, Entity, Modifiers, TestAppContext, VisualTestContext, WindowOptions, px, size,
};
use tokio::sync::mpsc::Receiver;
use vessel_app_link::{Command, Link};
use vessel_app_view::Machine;
use vessel_app_view::onboarding::Hidden;
use vessel_app_view::workspace::projects::ProjectsView;
use vessel_proto::workspace::{GitSupport, ProjectList};

use super::*;

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let at = cx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} is drawn"))
        .center();
    cx.simulate_click(at, Modifiers::none());
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

fn fixture(cx: &mut TestAppContext) -> (Entity<Shell>, &mut VisualTestContext, Receiver<Command>) {
    crate::shell::language_tests::init(cx);
    let (link, commands) = Link::detached(32).unwrap();
    let mut entity = None;
    let root = cx.update(|cx| {
        cx.open_window(WindowOptions::default(), |window, cx| {
            let shell = cx.new(|cx| paired_shell(window, cx, link));
            entity = Some(shell.clone());
            vessel_app_kit::root(shell, window, cx)
        })
        .unwrap()
    });
    let entity = entity.unwrap();
    let cx = VisualTestContext::from_window(root.into(), cx).into_mut();
    cx.simulate_resize(size(px(1280.0), px(900.0)));
    // A real window knows its size before the fleet hydration opens setup
    // and freezes the step list for this visit.
    entity.update_in(cx, |shell, window, cx| {
        shell.loaded = true;
        window.activate_window();
        cx.notify();
    });
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
    (entity, cx, commands)
}

fn paired_shell(window: &mut Window, cx: &mut Context<'_, Shell>, link: Link) -> Shell {
    let mut shell = Shell::with_test_link(window, cx, link);
    shell.prefs.kept = Kept::File {
        path: "fixture-app-prefs.json".to_owned(),
    };
    shell.fleet.machines.push(Machine {
        name: "fixture".to_owned(),
        reach: Reach::Online,
        sessions: Vec::new(),
        agents: Vec::new(),
        protocol: None,
        version: None,
        node: None,
        connection_epoch: None,
    });
    let _previous = shell.areas.workspace.projects.insert(
        "fixture".to_owned(),
        ProjectsView::Ready(ProjectList {
            projects: Vec::new(),
            git: GitSupport::Missing,
            more: false,
        }),
    );
    shell
}

fn reopen_completed(
    entity: &Entity<Shell>,
    cx: &mut VisualTestContext,
    commands: &mut Receiver<Command>,
    previous_visit: Visit,
) {
    let completed = entity.read_with(cx, |shell, _| {
        assert_eq!(
            shell.areas.onboarding.model.phase(),
            &Phase::Hidden(Hidden::Finished)
        );
        shell.prefs.setup.unwrap()
    });
    assert!(std::iter::from_fn(|| commands.try_recv().ok()).any(
        |command| matches!(command, Command::SavePrefs(saved) if saved.setup == Some(completed))
    ));

    entity.update_in(cx, |shell, window, cx| {
        assert!(shell.areas.onboarding.open().is_none());
        shell.open_settings(Some(Section::General), window, cx);
    });
    cx.run_until_parked();
    click(cx, "setup-reopen");
    entity.update_in(cx, |shell, window, cx| {
        let open = shell.areas.onboarding.open().unwrap();
        assert_eq!(open.step, Step::Theme);
        assert_eq!(shell.prefs.setup, Some(completed));
        assert_ne!(open.visit, previous_visit);
        shell.advance_onboarding(previous_visit, window, cx);
        assert_eq!(shell.areas.onboarding.open(), Some(open));
    });
}

#[gpui::test]
fn setup_skip_saved_on_startup_and_general_restarts_at_appearance(cx: &mut TestAppContext) {
    let (entity, cx, mut commands) = fixture(cx);
    let first = entity.read_with(cx, |shell, _| shell.areas.onboarding.open().unwrap().visit);
    click(cx, "setup-next");
    click(cx, "setup-skip");
    reopen_completed(&entity, cx, &mut commands, first);
}

#[gpui::test]
fn setup_finish_saves_and_general_reopens_at_appearance(cx: &mut TestAppContext) {
    let (entity, cx, mut commands) = fixture(cx);
    let first = entity.read_with(cx, |shell, _| shell.areas.onboarding.open().unwrap().visit);
    for &step in Step::list(Client::Desktop) {
        entity.read_with(cx, |shell, _| {
            let open = shell.areas.onboarding.open().unwrap();
            assert_eq!(open.client, Client::Desktop);
            assert_eq!(open.step, step);
            assert!(shell.prefs.setup.is_none());
        });
        click(cx, "setup-next");
    }
    reopen_completed(&entity, cx, &mut commands, first);
}

#[gpui::test]
fn general_setup_stays_closed_when_the_last_saved_host_is_gone(cx: &mut TestAppContext) {
    let (entity, cx, mut commands) = fixture(cx);
    click(cx, "setup-skip");
    let completed = entity.read_with(cx, |shell, _| shell.prefs.setup.unwrap());
    assert!(std::iter::from_fn(|| commands.try_recv().ok()).any(
        |command| matches!(command, Command::SavePrefs(saved) if saved.setup == Some(completed))
    ));
    entity.update_in(cx, |shell, window, cx| {
        shell.fleet.machines.clear();
        shell.open_settings(Some(Section::General), window, cx);
    });
    cx.run_until_parked();
    click(cx, "setup-reopen");
    entity.read_with(cx, |shell, _| {
        assert!(shell.areas.onboarding.open().is_none());
        assert_eq!(shell.prefs.setup, Some(completed));
    });
    assert!(
        std::iter::from_fn(|| commands.try_recv().ok())
            .all(|command| !matches!(command, Command::SavePrefs(_)))
    );
}
