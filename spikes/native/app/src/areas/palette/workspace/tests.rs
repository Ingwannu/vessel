//! Real Command Center keys and Back control, with an isolated workspace view.

use gpui::{AppContext as _, Modifiers, Render, TestAppContext, VisualTestContext};
use tokio::sync::mpsc;
use vessel_app_kit::ui::{Entity, IntoElement, div};
use vessel_app_link::{Command, sessions::Binding, workspace::Ask};
use vessel_app_view::{
    Machine, Reach,
    connection::{ConnectionContext, ConnectionEpochs, MachineKey},
    machine_book::Name,
    palette::PaletteTarget,
    sessions::SessionAddress,
};
use vessel_proto::{NodeId, SessionId};

use super::*;
use crate::areas::session::Open;

struct Probe {
    shell: Entity<Shell>,
    commands: mpsc::Receiver<Command>,
    epochs: ConnectionEpochs,
}

impl Render for Probe {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        self.shell.update(cx, |shell, cx| {
            let tokens = vessel_app_kit::tokens(cx);
            div()
                .size_full()
                .children(super::super::render(shell, &tokens, window, cx))
        })
    }
}

fn machine(connection: &ConnectionContext) -> Machine {
    Machine {
        reach: Reach::Online,
        node: Some(connection.node()),
        connection_epoch: Some(connection.epoch()),
        protocol: Some(vessel_proto::PROTOCOL_VERSION),
        ..Machine::unreachable(connection.machine().as_str().to_owned(), "fixture")
    }
}

fn setup(cx: &mut TestAppContext) -> (Entity<Probe>, &mut VisualTestContext) {
    crate::shell::language_tests::init(cx);
    cx.add_window_view(|window, cx| {
        let mut epochs = ConnectionEpochs::default();
        let connection = epochs
            .admit(MachineKey::from_book("workspace"), NodeId::random())
            .unwrap();
        let mut commands = None;
        let shell = cx.new(|cx| {
            let (mut shell, sent) = crate::shell::language_tests::with_commands(window, cx);
            commands = Some(sent);
            let session = SessionId::random();
            shell.route = Route::Session;
            shell.fleet.machines = vec![machine(&connection)];
            shell.areas.session.open = Some(Open {
                machine: "workspace".to_owned(),
                session,
                title: "Fixture session".to_owned(),
                agent: "Fixture".to_owned(),
                structured: true,
                live: true,
                archived_at: None,
                binding: Some(Binding::for_address(
                    Name::parse("workspace").unwrap(),
                    SessionAddress {
                        node: connection.node(),
                        session,
                    },
                )),
            });
            shell.open_palette(window, cx);
            shell
        });
        Probe {
            shell,
            commands: commands.unwrap(),
            epochs,
        }
    })
}

fn selected_result(shell: &Shell) -> Option<String> {
    let palette = &shell.areas.palette;
    let all = shell.palette_all();
    let groups = palette_groups(&all, &palette.query);
    palette.cursor.resolved(&ids(&groups)).map(str::to_owned)
}

fn choose_workspace(probe: &Entity<Probe>, cx: &mut VisualTestContext) -> String {
    cx.run_until_parked();
    let (position, row) = probe.read_with(cx, |probe, cx| {
        let shell = probe.shell.read(cx);
        let all = shell.palette_all();
        let groups = palette_groups(&all, &shell.areas.palette.query);
        let row = all
            .iter()
            .find(|entry| matches!(entry.target, PaletteTarget::WorkspaceActions(_)))
            .unwrap();
        (
            ids(&groups).iter().position(|id| *id == row.id).unwrap(),
            row.id.clone(),
        )
    });
    assert!(position > 0, "the fixture must start on a different result");
    for _ in 0..position {
        cx.simulate_keystrokes("down");
    }
    probe.read_with(cx, |probe, cx| {
        assert_eq!(
            selected_result(probe.shell.read(cx)).as_deref(),
            Some(row.as_str())
        );
    });
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    row
}

fn assert_parent(probe: &Entity<Probe>, cx: &mut VisualTestContext, selected: &str) {
    probe.read_with(cx, |probe, cx| {
        let shell = probe.shell.read(cx);
        let palette = &shell.areas.palette;
        assert!(palette.is_open());
        assert!(palette.page.is_none());
        assert_eq!(palette.query, "workspace");
        assert_eq!(palette.search.text(cx), "workspace");
        assert_eq!(selected_result(shell).as_deref(), Some(selected));
    });
}

#[gpui::test]
fn workspace_actions_back_and_escape_restore_the_parent_query_and_keyboard_row(
    cx: &mut TestAppContext,
) {
    let (probe, cx) = setup(cx);
    cx.run_until_parked();
    cx.simulate_input("workspace");
    let root_row = choose_workspace(&probe, cx);
    cx.simulate_input("scripts");
    cx.run_until_parked();
    let back = cx.debug_bounds("palette-page-back").unwrap();
    cx.simulate_click(back.center(), Modifiers::none());
    cx.run_until_parked();
    assert_parent(&probe, cx, &root_row);

    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert!(cx.debug_bounds("palette-page-back").is_some());
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert_parent(&probe, cx, &root_row);
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    probe.read_with(cx, |probe, cx| {
        assert!(!probe.shell.read(cx).areas.palette.is_open());
    });
}

#[gpui::test]
fn workspace_actions_fall_back_when_the_original_result_disappears(cx: &mut TestAppContext) {
    let (probe, cx) = setup(cx);
    cx.run_until_parked();
    cx.simulate_input("workspace");
    let root_row = choose_workspace(&probe, cx);
    probe.update(cx, |probe, cx| {
        let replacement = probe
            .epochs
            .admit(MachineKey::from_book("workspace"), NodeId::random())
            .unwrap();
        probe.shell.update(cx, |shell, cx| {
            shell.fleet.machines = vec![machine(&replacement)];
            assert!(shell.palette_all().is_empty());
            cx.notify();
        });
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert_parent(&probe, cx, "machine-workspace");
    probe.read_with(cx, |probe, cx| {
        let shell = probe.shell.read(cx);
        assert!(shell.palette_all().iter().all(|entry| entry.id != root_row));
    });
}

#[gpui::test]
fn workspace_actions_runs_the_existing_scripts_controller(cx: &mut TestAppContext) {
    let (probe, cx) = setup(cx);
    cx.run_until_parked();
    cx.simulate_input("workspace");
    let _root = choose_workspace(&probe, cx);
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    probe.update(cx, |probe, cx| {
        let shell = probe.shell.read(cx);
        assert!(!shell.areas.palette.is_open());
        let open = shell.areas.session.open.as_ref().unwrap();
        let (machine, ask) = std::iter::from_fn(|| probe.commands.try_recv().ok())
            .find_map(|command| {
                if let Command::Workspace {
                    machine,
                    ask: Ask::Scripts(ask),
                } = command
                {
                    Some((machine, ask))
                } else {
                    None
                }
            })
            .expect("Scripts opens through the depicted workspace's existing link controller");
        assert_eq!(machine, open.machine);
        assert_eq!(ask.session, open.session);
        assert_eq!(ask.node, Some(open.binding.as_ref().unwrap().address.node));
    });
}
