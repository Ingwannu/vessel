//! Real menu activation and typed frames through the original Link admission.

use std::time::Duration;

use gpui::{AppContext as _, Modifiers, Render, TestAppContext, VisualTestContext};
use vessel_app_kit::ui::{Entity, IntoElement, ParentElement as _, Styled as _, div, px};
use vessel_app_link::{
    Event, Link, labels,
    sessions::Binding,
    testing::{Reconnect, Scenario},
};
use vessel_app_view::{
    Machine, Reach, connection::ConnectionContext, machine_book::Name, sessions::SessionAddress,
};
use vessel_proto::registry::{
    GetRegistry, RegistryRevision, RegistrySnapshot, WorkspaceAutomation, WorkspaceBacking,
    WorkspaceDescriptor, WorkspaceLifecycle, WorkspaceMembership, WorkspacePin, WorkspaceResource,
    WorkspaceVisibility,
};
use vessel_proto::{Call, Outcome, ProjectId, Reply, SessionId, WorkspaceId};

use super::*;
use crate::areas::session::Open;

struct Probe(Entity<Shell>);

impl Render for Probe {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        self.0.update(cx, |shell, cx| {
            let tokens = vessel_app_kit::tokens(cx);
            div()
                .size_full()
                // The header's flex row keeps the measured trigger wrapper
                // at the button's width. In a block it fills the whole window.
                .child(div().flex().flex_row().child(super::super::trigger(
                    shell,
                    super::super::Header::Bar,
                    vessel_app_kit::ControlSizing::Pointer,
                    &tokens,
                    cx,
                )))
                .children(super::super::overlay(shell, &tokens, window, cx))
                .children(overlay(shell, &tokens, window, cx))
        })
    }
}

fn setup(cx: &mut TestAppContext) -> (Entity<Probe>, &mut VisualTestContext, Scenario) {
    crate::shell::language_tests::init(cx);
    let (link, scene) = Scenario::start(&Name::parse("fixture").unwrap()).unwrap();
    let (probe, cx) = cx.add_window_view(move |window, cx| {
        Probe(cx.new(|cx| Shell::with_test_link(window, cx, link)))
    });
    cx.simulate_resize(gpui::size(px(1200.0), px(800.0)));
    (probe, cx, scene)
}

fn machine(connection: &ConnectionContext) -> Machine {
    Machine {
        reach: Reach::Online,
        node: Some(connection.node()),
        connection_epoch: Some(connection.epoch()),
        protocol: vessel_proto::workspace_labels::WORKSPACE_LABELS,
        ..Machine::unreachable(connection.machine().as_str().to_owned(), "fixture")
    }
}

fn show(shell: &mut Shell, connection: &ConnectionContext) -> SessionId {
    shell.fleet.machines = vec![machine(connection)];
    let session = SessionId::random();
    shell.route = Route::Session;
    shell.areas.session.open = Some(Open {
        machine: connection.machine().as_str().to_owned(),
        session,
        title: "Unchanged agent".to_owned(),
        agent: "fixture".to_owned(),
        structured: true,
        live: true,
        archived_at: None,
        binding: Some(Binding::for_address(
            Name::parse(connection.machine().as_str()).unwrap(),
            SessionAddress {
                node: connection.node(),
                session,
            },
        )),
    });
    session
}

fn registry(connection: &ConnectionContext, session: SessionId) -> RegistrySnapshot {
    let row = WorkspaceDescriptor {
        id: WorkspaceId::random(),
        project: ProjectId::random(),
        path: "/fixtures/shared-checkout".into(),
        title: None,
        automation: WorkspaceAutomation::Allowed,
        pin: WorkspacePin::Unpinned,
        backing: WorkspaceBacking::Local,
        lifecycle: WorkspaceLifecycle::Active,
        visibility: WorkspaceVisibility::Foreground,
        created_at: chrono::DateTime::UNIX_EPOCH,
        revision: RegistryRevision::ZERO,
    };
    RegistrySnapshot {
        labels: Vec::new(),
        node: connection.node(),
        revision: RegistryRevision::ZERO,
        memberships: vec![WorkspaceMembership {
            workspace: row.id,
            resource: WorkspaceResource::Session { session },
        }],
        workspaces: vec![
            row.clone(),
            WorkspaceDescriptor {
                id: WorkspaceId::random(),
                ..row
            },
        ],
    }
}

fn registry_follow(
    shell: &mut Shell,
    snapshot: RegistrySnapshot,
    connection: &ConnectionContext,
    request: &labels::Request,
    cx: &mut Context<'_, Shell>,
) {
    assert!(matches!(request.ask, labels::Command::Registry { .. }));
    shell.labels_answer(
        labels::Event {
            context: connection.clone(),
            ticket: request.ticket,
            answer: labels::Answer::Registry(Ok(Box::new(snapshot))),
        },
        cx,
    );
}

fn frame_read(scene: &mut Scenario, shell: &Shell, snapshot: RegistrySnapshot) {
    let link = shell.fixture_link();
    assert_eq!(
        scene.request(link).unwrap(),
        Call::GetRegistry(GetRegistry::default())
    );
    scene
        .reply(link, Outcome::Ok(Reply::GetRegistry(snapshot)))
        .unwrap();
}

fn frame_write(scene: &mut Scenario, shell: &Shell, row: WorkspaceDescriptor) -> Answer {
    let link = shell.fixture_link();
    assert!(
        matches!(scene.request(link).unwrap(), Call::RenameWorkspace(request)
        if request.workspace == row.id && request.title == row.title)
    );
    scene
        .reply(link, Outcome::Ok(Reply::RenameWorkspace(row)))
        .unwrap();
    answer(scene, shell)
}

fn answer(scene: &mut Scenario, shell: &Shell) -> Answer {
    for _ in 0..16 {
        if let Event::WorkspaceTitle(answer) = scene.event(shell.fixture_link()).unwrap() {
            return answer;
        }
    }
    panic!("workspace-name answer did not arrive");
}

fn open_menu(
    probe: &Entity<Probe>,
    cx: &mut VisualTestContext,
    connection: &ConnectionContext,
    workspace: WorkspaceId,
) {
    probe.read_with(cx, |probe, cx| {
        let (target, _) = selected(probe.0.read(cx))
            .expect("the followed registry must resolve the open workspace before the click");
        assert_eq!(&target.connection, connection);
        assert_eq!(target.workspace, workspace);
    });
    cx.run_until_parked();
    let trigger = cx.debug_bounds("workspace-actions-button").unwrap();
    assert_eq!(trigger.size.width, px(26.0));
    cx.simulate_click(trigger.center(), Modifiers::none());
    cx.run_until_parked();
    probe.read_with(cx, |probe, cx| {
        assert!(
            probe.0.read(cx).areas.layout.workspace_menu.menu.is_open(),
            "clicking the rendered trigger should open Workspace actions"
        );
    });
    // Rename is the rendered row immediately after Copy path, Import and Scripts.
    let row = cx
        .debug_bounds("menu-row-3")
        .expect("Rename should render for the selected workspace");
    cx.simulate_click(row.center(), Modifiers::none());
    cx.run_until_parked();
    probe.read_with(cx, |probe, cx| {
        let shell = probe.0.read(cx);
        let edit = shell
            .areas
            .layout
            .workspace_menu
            .title
            .edit
            .as_ref()
            .expect("clicking the rendered Rename row should open the editor");
        assert_eq!(&edit.target.connection, connection);
        assert_eq!(edit.target.workspace, workspace);
    });
}

fn click(cx: &mut VisualTestContext, control: &'static str) {
    cx.run_until_parked();
    let bounds = cx.debug_bounds(control).unwrap();
    cx.simulate_click(bounds.center(), Modifiers::none());
    cx.run_until_parked();
}

fn start_registry(
    probe: &Entity<Probe>,
    cx: &mut VisualTestContext,
    connection: &ConnectionContext,
) -> (
    RegistrySnapshot,
    Option<Link>,
    crate::areas::labels::fixtures::Sent,
) {
    let (detached, mut observations) = Link::detached(16).unwrap();
    let (snapshot, observer) = probe.update(cx, |probe, cx| {
        probe.0.update(cx, |shell, cx| {
            let session = show(shell, connection);
            let snapshot = registry(connection, session);
            let framed_link = shell.swap_test_link(Some(detached));
            shell.labels_fleet(cx);
            let _catalog = crate::areas::labels::fixtures::sent(&mut observations);
            let registry_request = crate::areas::labels::fixtures::sent(&mut observations);
            registry_follow(shell, snapshot.clone(), connection, &registry_request, cx);
            (snapshot, shell.swap_test_link(framed_link))
        })
    });
    (snapshot, observer, observations)
}

fn set_field(probe: &Entity<Probe>, cx: &mut VisualTestContext, title: &str) {
    probe.update_in(cx, |probe, window, cx| {
        probe.0.update(cx, |shell, cx| {
            let edit = shell
                .areas
                .layout
                .workspace_menu
                .title
                .edit
                .as_ref()
                .unwrap();
            edit.field.set_text(title, window, cx);
        });
    });
}

#[gpui::test]
fn workspace_name_menu_saves_and_resets_on_the_original_admission(cx: &mut TestAppContext) {
    let (probe, cx, mut scene) = setup(cx);
    let connection = scene.context();
    let (mut snapshot, observer, mut observations) = start_registry(&probe, cx, &connection);
    open_menu(&probe, cx, &connection, snapshot.workspaces[0].id);
    set_field(&probe, cx, "  Renamed workspace  ");
    click(cx, "workspace-name-save");

    let mut saved = snapshot.workspaces[0].clone();
    saved.title = Some("Renamed workspace".parse().unwrap());
    saved.revision = saved.revision.next().unwrap();
    let framed = probe.update(cx, |probe, cx| {
        probe.0.update(cx, |shell, cx| {
            assert!(shell.areas.layout.workspace_menu.title.edit.is_some());
            frame_read(&mut scene, shell, snapshot.clone());
            let reply = frame_write(&mut scene, shell, saved.clone());
            assert!(reply.confirmed());
            assert!(display_name(shell).is_none());
            shell.workspace_title_answer(&reply, cx);
            assert!(shell.areas.layout.workspace_menu.title.edit.is_none());
            assert_eq!(
                shell.areas.session.open.as_ref().unwrap().title,
                "Unchanged agent"
            );
            shell.swap_test_link(observer)
        })
    });

    cx.executor().advance_clock(Duration::from_secs(2));
    cx.run_until_parked();
    snapshot.revision = saved.revision;
    snapshot.workspaces[0] = saved.clone();
    let observer = probe.update(cx, |probe, cx| {
        probe.0.update(cx, |shell, cx| {
            let next = crate::areas::labels::fixtures::sent(&mut observations);
            registry_follow(shell, snapshot.clone(), &connection, &next, cx);
            assert_eq!(display_name(shell), Some("Renamed workspace"));
            shell.swap_test_link(framed)
        })
    });
    open_menu(&probe, cx, &connection, snapshot.workspaces[0].id);
    probe.read_with(cx, |probe, cx| {
        let edit = probe
            .0
            .read(cx)
            .areas
            .layout
            .workspace_menu
            .title
            .edit
            .as_ref()
            .unwrap();
        assert_eq!(edit.field.text(cx), "Renamed workspace");
    });
    click(cx, "workspace-name-reset");
    let framed = probe.update(cx, |probe, cx| {
        probe.0.update(cx, |shell, cx| {
            frame_read(&mut scene, shell, snapshot.clone());
            saved.title = None;
            saved.revision = saved.revision.next().unwrap();
            let reply = frame_write(&mut scene, shell, saved.clone());
            assert!(reply.confirmed());
            shell.workspace_title_answer(&reply, cx);
            assert!(shell.areas.layout.workspace_menu.title.edit.is_none());
            shell.swap_test_link(observer)
        })
    });
    cx.executor().advance_clock(Duration::from_secs(2));
    cx.run_until_parked();
    snapshot.revision = saved.revision;
    snapshot.workspaces[0] = saved;
    probe.update(cx, |probe, cx| {
        probe.0.update(cx, |shell, cx| {
            let next = crate::areas::labels::fixtures::sent(&mut observations);
            registry_follow(shell, snapshot, &connection, &next, cx);
            assert!(display_name(shell).is_none());
            let _observer = shell.swap_test_link(framed);
            scene.close(shell.fixture_link()).unwrap();
        });
    });
}

#[gpui::test]
fn workspace_name_rejects_changed_membership_and_a_retired_reply(cx: &mut TestAppContext) {
    let (probe, cx, mut scene) = setup(cx);
    let connection = scene.context();
    let (snapshot, _observer, _observations) = start_registry(&probe, cx, &connection);
    open_menu(&probe, cx, &connection, snapshot.workspaces[0].id);
    set_field(&probe, cx, "Same-folder workspace");
    click(cx, "workspace-name-save");
    probe.update(cx, |probe, cx| {
        probe.0.update(cx, |shell, cx| {
            let mut shifted = snapshot.clone();
            shifted.memberships[0].workspace = shifted.workspaces[1].id;
            frame_read(&mut scene, shell, shifted);
            let refusal = answer(&mut scene, shell);
            assert!(!refusal.confirmed());
            shell.workspace_title_answer(&refusal, cx);
            let edit = shell
                .areas
                .layout
                .workspace_menu
                .title
                .edit
                .as_ref()
                .unwrap();
            assert!(edit.failed);
            assert_eq!(edit.field.text(cx), "Same-folder workspace");
            assert!(
                scene
                    .transcript(shell.fixture_link())
                    .unwrap()
                    .iter()
                    .all(|call| matches!(call, Call::GetRegistry(_)))
            );
        });
    });
    click(cx, "workspace-name-save");
    probe.update(cx, |probe, cx| {
        probe.0.update(cx, |shell, cx| {
            let saved = WorkspaceDescriptor {
                title: Some("Same-folder workspace".parse().unwrap()),
                ..snapshot.workspaces[0].clone()
            };
            frame_read(&mut scene, shell, snapshot);
            let stale = frame_write(&mut scene, shell, saved);
            assert!(stale.confirmed());
            let other = scene
                .reconnect(shell.fixture_link(), Reconnect::DifferentNode)
                .unwrap();
            shell.fleet.machines = vec![machine(&other)];
            assert!(!stale.confirmed());
            shell.workspace_title_answer(&stale, cx);
            assert!(display_name(shell).is_none());
            assert!(shell.areas.layout.workspace_menu.title.edit.is_none());
            assert!(scene.transcript(shell.fixture_link()).unwrap().is_empty());
            scene.close(shell.fixture_link()).unwrap();
        });
    });
}
