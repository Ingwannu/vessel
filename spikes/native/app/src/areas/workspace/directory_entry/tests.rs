//! Click Settings' real action, then exercise the registry request on a framed Link.

use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext, px, size};
use vessel_app_link::{Event, testing::Scenario};
use vessel_app_view::{Machine, Reach, machine_book::Name, settings::Section};
use vessel_proto::{
    Ack, Call, ErrorCode, Outcome, PROTOCOL_VERSION, Reply, WireError,
    registry::{RegistryRevision, WorkspaceAutomation, WorkspaceBacking, WorkspacePin},
};

use super::*;

const WORKSPACE: &str = "00000000-0000-4000-8000-000000000001";
const CONTROL: &str = "workspace-directory-00000000-0000-4000-8000-000000000001";

fn click(cx: &mut VisualTestContext, control: &'static str) {
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let bounds = cx.debug_bounds(control);
    assert!(bounds.is_some(), "missing {control}");
    if let Some(bounds) = bounds {
        cx.simulate_click(bounds.center(), Modifiers::none());
    }
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

fn setup(cx: &mut TestAppContext) -> Option<(Entity<Shell>, &mut VisualTestContext, Scenario)> {
    crate::shell::language_tests::init(cx);
    let name = Name::parse("fixture").ok()?;
    let (link, scene) = Scenario::start(&name).ok()?;
    let (shell, cx) = cx.add_window_view(move |window, cx| {
        let mut shell = Shell::with_test_link(window, cx, link);
        assert!(shell.fixture_hide_sidebar_usage().is_some());
        shell
    });
    cx.simulate_resize(size(px(1280.0), px(800.0)));
    cx.update(|window, _| window.activate_window());
    shell.update_in(cx, |shell, window, cx| {
        let context = scene.context();
        let mut host = Machine::unreachable("fixture".to_owned(), "fixture");
        host.reach = Reach::Online;
        host.node = Some(context.node());
        host.connection_epoch = Some(context.epoch());
        host.protocol = Some(PROTOCOL_VERSION);
        shell.fleet.machines = vec![host];
        shell.open_settings(Some(Section::Projects), window, cx);
    });
    click(cx, "open-workspace-directory-panel");
    assert!(cx.debug_bounds("workspace-directory").is_some());
    Some((shell, cx, scene))
}

fn descriptor(
    revision: RegistryRevision,
    lifecycle: WorkspaceLifecycle,
) -> Option<WorkspaceDescriptor> {
    Some(WorkspaceDescriptor {
        id: WORKSPACE.parse().ok()?,
        project: "00000000-0000-4000-8000-000000000002".parse().ok()?,
        path: "/fixture/project".into(),
        title: None,
        automation: WorkspaceAutomation::Allowed,
        pin: WorkspacePin::Unpinned,
        backing: WorkspaceBacking::Local,
        lifecycle,
        visibility: WorkspaceVisibility::Foreground,
        created_at: chrono::DateTime::UNIX_EPOCH,
        revision,
    })
}

fn registry(scene: &Scenario, rows: Vec<WorkspaceDescriptor>) -> Outcome {
    Outcome::Ok(Reply::GetRegistry(RegistrySnapshot {
        labels: Vec::new(),
        node: scene.context().node(),
        revision: RegistryRevision::ZERO,
        workspaces: rows,
        memberships: Vec::new(),
    }))
}

fn deliver(shell: &Entity<Shell>, cx: &mut VisualTestContext, scene: &mut Scenario) {
    let delivered = shell.update(cx, |shell, cx| {
        for _ in 0..16 {
            let Ok(event) = scene.event(shell.fixture_link()) else {
                return false;
            };
            if let Event::Workspace { machine, answer } = event {
                return shell.workspace_answer(&machine, answer, cx);
            }
        }
        false
    });
    assert!(delivered, "expected a correlated workspace response");
    cx.run_until_parked();
}

#[gpui::test]
fn settings_restores_only_the_inspected_workspace_revision(cx: &mut TestAppContext) {
    let (shell, cx, mut scene) = setup(cx).expect("mount Settings on the synthetic fixture host");
    let archived = descriptor(
        RegistryRevision::ZERO,
        WorkspaceLifecycle::Archived {
            at: chrono::DateTime::UNIX_EPOCH,
        },
    )
    .expect("valid archived fixture descriptor");
    let snapshot = registry(&scene, vec![archived.clone()]);
    shell.read_with(cx, |shell, _| {
        let call = scene.request(shell.fixture_link()).unwrap();
        assert!(
            matches!(call, Call::GetRegistry(_)),
            "expected registry read, got {call:?}"
        );
        scene.reply(shell.fixture_link(), snapshot).unwrap();
    });
    deliver(&shell, cx, &mut scene);
    click(cx, CONTROL);
    click(cx, "workspace-directory-restore");
    let node = scene.context().node();
    shell.read_with(cx, |shell, _| {
        assert!(matches!(scene.request(shell.fixture_link()).unwrap(),
            Call::RestoreWorkspace(ask) if ask.node == node && ask.workspace == archived.id && ask.expected == archived.revision));
        scene.reply(shell.fixture_link(), Outcome::Err(WireError::new(ErrorCode::Conflict, "inspect again"))).unwrap();
    });
    deliver(&shell, cx, &mut scene);
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("workspace-directory-restore").is_none());

    let newer = descriptor(archived.revision.next().unwrap(), archived.lifecycle)
        .expect("valid fixture descriptor");
    let snapshot = registry(&scene, vec![newer.clone()]);
    click(cx, "workspace-directory-refresh");
    shell.read_with(cx, |shell, _| {
        let call = scene.request(shell.fixture_link()).unwrap();
        assert!(
            matches!(call, Call::GetRegistry(_)),
            "expected registry read, got {call:?}"
        );
        scene.reply(shell.fixture_link(), snapshot).unwrap();
    });
    deliver(&shell, cx, &mut scene);
    click(cx, "workspace-directory-restore");
    shell.read_with(cx, |shell, _| {
        assert!(matches!(scene.request(shell.fixture_link()).unwrap(),
            Call::RestoreWorkspace(ask) if ask.node == node && ask.workspace == newer.id && ask.expected == newer.revision));
        scene.reply(shell.fixture_link(), Outcome::Ok(Reply::RestoreWorkspace(Ack))).unwrap();
    });
    let active = descriptor(newer.revision.next().unwrap(), WorkspaceLifecycle::Active)
        .expect("valid fixture descriptor");
    let snapshot = registry(&scene, vec![active.clone()]);
    shell.read_with(cx, |shell, _| {
        let call = scene.request(shell.fixture_link()).unwrap();
        assert!(
            matches!(call, Call::GetRegistry(_)),
            "expected registry read, got {call:?}"
        );
        scene.reply(shell.fixture_link(), snapshot).unwrap();
    });
    deliver(&shell, cx, &mut scene);
    shell.read_with(cx, |shell, _| {
        assert_eq!(shell.route, Route::Workspace);
        assert_eq!(
            shell.areas.workspace.directory_entry.selected(),
            Some(&active)
        );
        assert!(shell.areas.session.open.is_none());
        scene.close(shell.fixture_link()).unwrap();
    });
}

#[gpui::test]
fn settings_opens_an_empty_workspace_by_its_returned_id(cx: &mut TestAppContext) {
    if OPEN_PROJECT_WORKSPACE_PROTOCOL.is_none() {
        return;
    }
    let (shell, cx, mut scene) = setup(cx).expect("mount Settings on the synthetic fixture host");
    let snapshot = registry(&scene, Vec::new());
    shell.read_with(cx, |shell, _| {
        let call = scene.request(shell.fixture_link()).unwrap();
        assert!(
            matches!(call, Call::GetRegistry(_)),
            "expected registry read, got {call:?}"
        );
        scene.reply(shell.fixture_link(), snapshot).unwrap();
    });
    deliver(&shell, cx, &mut scene);

    click(cx, "workspace-directory-field");
    cx.simulate_input("/fixture/project");
    cx.simulate_keystrokes("enter");
    let active = descriptor(RegistryRevision::ZERO, WorkspaceLifecycle::Active)
        .expect("valid fixture descriptor");
    let node = scene.context().node();
    shell.read_with(cx, |shell, _| {
        assert!(matches!(scene.request(shell.fixture_link()).unwrap(),
            Call::OpenProjectWorkspace(ask) if ask.node == node && ask.path == active.path));
        scene
            .reply(
                shell.fixture_link(),
                Outcome::Ok(Reply::OpenProjectWorkspace(active.clone())),
            )
            .unwrap();
    });
    let snapshot = registry(&scene, vec![active.clone()]);
    shell.read_with(cx, |shell, _| {
        let call = scene.request(shell.fixture_link()).unwrap();
        assert!(
            matches!(call, Call::GetRegistry(_)),
            "expected registry read, got {call:?}"
        );
        scene.reply(shell.fixture_link(), snapshot).unwrap();
    });
    deliver(&shell, cx, &mut scene);
    shell.read_with(cx, |shell, _| {
        assert_eq!(shell.route, Route::Workspace);
        assert_eq!(
            shell.areas.workspace.directory_entry.selected(),
            Some(&active)
        );
        assert!(shell.areas.session.open.is_none());
        scene.close(shell.fixture_link()).unwrap();
    });
}
