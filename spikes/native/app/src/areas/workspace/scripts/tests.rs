//! The Scripts pane reuses a real terminal-list reply's node-wide revision.

use gpui::{AppContext as _, Render, TestAppContext};
use tokio::sync::mpsc::Receiver;
use vessel_app_kit::ui::{Entity, IntoElement};
use vessel_app_link::Command;
use vessel_app_link::terminals::{Answer, Reply};
use vessel_app_link::workspace::{ScriptAction, ScriptChange, ScriptChangeReceipt};
use vessel_app_view::{Machine, Reach};
use vessel_proto::TerminalId;
use vessel_proto::scripts::{ScriptEntry, ScriptKind, ScriptName, ScriptRunOutcome};
use vessel_proto::terminals::{TerminalInfo, TerminalKind, TerminalList, TerminalPlace};
use vessel_proto::workspace::ProjectCommands;
use vessel_proto::{NodeId, SessionId};

use super::*;
use crate::areas::session::Open;
use crate::routes::Route;
use crate::shell::language_tests;

struct Probe(Entity<Shell>, Receiver<Command>);

impl Render for Probe {
    fn render(&mut self, _: &mut Window, _: &mut Context<'_, Self>) -> impl IntoElement {
        div()
    }
}

fn fixture(window: &mut Window, cx: &mut Context<'_, Probe>) -> Probe {
    let mut commands = None;
    let shell = cx.new(|cx| {
        let (mut shell, queue) = language_tests::with_commands(window, cx);
        commands = Some(queue);
        shell.route = Route::Session;
        shell.fleet.machines.push(Machine {
            name: "fixture".to_owned(),
            reach: Reach::Online,
            sessions: Vec::new(),
            agents: Vec::new(),
            protocol: Some(vessel_proto::PROTOCOL_VERSION),
            version: None,
            node: Some(NodeId::random()),
            connection_epoch: None,
        });
        shell.areas.session.open = Some(Open {
            machine: "fixture".to_owned(),
            session: SessionId::random(),
            title: "Fixture project".to_owned(),
            agent: "Fixture agent".to_owned(),
            structured: false,
            live: true,
            archived_at: None,
            binding: None,
        });
        shell
    });
    Probe(shell, commands.unwrap())
}

fn script_requests(queue: &mut Receiver<Command>) -> Vec<ScriptRead> {
    std::iter::from_fn(|| queue.try_recv().ok())
        .filter_map(|command| {
            if let Command::Workspace {
                ask: Ask::Scripts(ask),
                ..
            } = command
            {
                Some(ask)
            } else {
                None
            }
        })
        .collect()
}

fn changes(queue: &mut Receiver<Command>) -> Vec<ScriptChange> {
    std::iter::from_fn(|| queue.try_recv().ok())
        .filter_map(|command| {
            if let Command::Workspace {
                ask: Ask::ChangeScript(ask),
                ..
            } = command
            {
                Some(ask)
            } else {
                None
            }
        })
        .collect()
}

fn listed(shell: &mut Shell, place: TerminalPlace, revision: u64, cx: &mut Context<'_, Shell>) {
    shell.terminal_tabs_poll();
    shell.terminal_tabs_answer(
        Answer {
            machine: "fixture".to_owned(),
            reply: Reply::Listed {
                place,
                result: Ok(TerminalList {
                    terminals: Vec::new(),
                    revision,
                }),
                waits: false,
            },
        },
        cx,
    );
}

#[gpui::test]
fn visible_scripts_refresh_once_after_a_terminal_revision_changes(cx: &mut TestAppContext) {
    language_tests::init(cx);
    let (probe, cx) = cx.add_window_view(fixture);
    probe.update_in(cx, |probe, window, cx| {
        probe.0.update(cx, |shell, cx| {
            let workspace = layout::current_key(shell).unwrap();
            let place = terminal_tabs::place_of(shell, &workspace).unwrap();
            listed(shell, place.clone(), 1, cx);
            shell.open_scripts(window, cx);
            let [first]: [ScriptRead; 1] = script_requests(&mut probe.1).try_into().unwrap();
            let tab = shell.areas.workspace.scripts.shown.as_ref().unwrap().tab;

            listed(shell, place, 2, cx);
            refresh(shell, workspace.clone(), tab, window, cx);
            assert!(
                script_requests(&mut probe.1).is_empty(),
                "one read at a time"
            );

            shell.scripts_read(
                "fixture",
                first,
                Ok(Box::new(ScriptList {
                    root: "fixture".into(),
                    commands: ProjectCommands::None,
                    runs: Vec::new(),
                })),
            );
            refresh(shell, workspace.clone(), tab, window, cx);
            refresh(shell, workspace, tab, window, cx);
            let [updated]: [ScriptRead; 1] = script_requests(&mut probe.1).try_into().unwrap();
            assert_eq!(updated.session, first.session);
            assert_ne!(updated.id, first.id);
            let read = shell.areas.workspace.scripts.shown.as_ref().unwrap();
            assert!(
                matches!(read.result.as_ref(), Some(Ok(_))),
                "keep the prior snapshot"
            );
        });
    });
}

#[gpui::test]
fn run_uses_the_approved_row_once_and_rereads_after_settlement(cx: &mut TestAppContext) {
    language_tests::init(cx);
    let (probe, cx) = cx.add_window_view(fixture);
    probe.update_in(cx, |probe, window, cx| {
        probe.0.update(cx, |shell, cx| {
            let workspace = layout::current_key(shell).unwrap();
            shell.open_scripts(window, cx);
            let [read]: [ScriptRead; 1] = script_requests(&mut probe.1).try_into().unwrap();
            let tab = shell.areas.workspace.scripts.shown.as_ref().unwrap().tab;
            let source = actions::Source {
                workspace: workspace.clone(),
                tab,
                read,
            };
            let script: ScriptName = "checks".parse().unwrap();
            shell.scripts_read("fixture", read, Ok(Box::new(script_list(&script))));

            let action = ScriptAction::Run(script);
            shell.change_from_scripts(&source, action.clone(), window, cx);
            shell.change_from_scripts(&source, action.clone(), window, cx);
            let [run]: [ScriptChange; 1] = changes(&mut probe.1).try_into().unwrap();
            assert_eq!(run.session, read.session);
            assert_eq!(run.action, action);
            assert_eq!(Some(run.node), read.node);

            let outcome = ScriptRunOutcome::NeedsApproval {
                commands: ProjectCommands::None,
            };
            shell.script_changed(
                "fixture",
                &run,
                Ok(ScriptChangeReceipt::Run(Box::new(outcome))),
                cx,
            );
            refresh(shell, workspace, tab, window, cx);
            assert_eq!(script_requests(&mut probe.1).len(), 1);

            shell.change_from_scripts(&source, action, window, cx);
            assert!(probe.1.try_recv().is_err(), "old row cannot resubmit");
        });
    });
}

#[gpui::test]
fn stopping_a_removed_script_targets_only_the_observed_live_run(cx: &mut TestAppContext) {
    language_tests::init(cx);
    let (probe, cx) = cx.add_window_view(fixture);
    probe.update_in(cx, |probe, window, cx| {
        probe.0.update(cx, |shell, cx| {
            let workspace = layout::current_key(shell).unwrap();
            shell.open_scripts(window, cx);
            let [read]: [ScriptRead; 1] = script_requests(&mut probe.1).try_into().unwrap();
            let tab = shell.areas.workspace.scripts.shown.as_ref().unwrap().tab;
            let source = actions::Source {
                workspace: workspace.clone(),
                tab,
                read,
            };
            let id = TerminalId::random();
            let run = live_run(id, read, "removed".parse().unwrap());
            shell.scripts_read(
                "fixture",
                read,
                Ok(Box::new(ScriptList {
                    root: "fixture".into(),
                    commands: ProjectCommands::None,
                    runs: vec![run],
                })),
            );
            let unobserved = ScriptAction::Stop(TerminalId::random());
            shell.change_from_scripts(&source, unobserved, window, cx);
            shell.change_from_scripts(&source, ScriptAction::Restart(id), window, cx);
            let stop = ScriptAction::Stop(id);
            shell.change_from_scripts(&source, stop.clone(), window, cx);
            let [change]: [ScriptChange; 1] = changes(&mut probe.1).try_into().unwrap();
            assert_eq!(change.action, stop);
            shell.script_changed("fixture", &change, Ok(ScriptChangeReceipt::Stopping), cx);
            refresh(shell, workspace, tab, window, cx);
            assert_eq!(script_requests(&mut probe.1).len(), 1);
        });
    });
}

#[gpui::test]
fn restart_addresses_the_current_approved_live_run(cx: &mut TestAppContext) {
    language_tests::init(cx);
    let (probe, cx) = cx.add_window_view(fixture);
    probe.update_in(cx, |probe, window, cx| {
        probe.0.update(cx, |shell, cx| {
            let workspace = layout::current_key(shell).unwrap();
            let place = terminal_tabs::place_of(shell, &workspace).unwrap();
            listed(shell, place.clone(), 1, cx);
            shell.open_scripts(window, cx);
            let [read]: [ScriptRead; 1] = script_requests(&mut probe.1).try_into().unwrap();
            let tab = shell.areas.workspace.scripts.shown.as_ref().unwrap().tab;
            let source = actions::Source {
                workspace,
                tab,
                read,
            };
            let name = "checks".parse().unwrap();
            let mut list = script_list(&name);
            let id = TerminalId::random();
            list.runs.push(live_run(id, read, name));
            let restart = ScriptAction::Restart(id);

            shell.scripts_read("fixture", read, Ok(Box::new(list.clone())));
            listed(shell, place, 2, cx);
            shell.change_from_scripts(&source, restart.clone(), window, cx);
            assert!(
                changes(&mut probe.1).is_empty(),
                "old revision cannot restart"
            );

            refresh(shell, source.workspace.clone(), source.tab, window, cx);
            let [current]: [ScriptRead; 1] = script_requests(&mut probe.1).try_into().unwrap();
            shell.scripts_read("fixture", current, Ok(Box::new(list)));
            let source = actions::Source {
                read: current,
                ..source
            };
            shell.change_from_scripts(&source, restart.clone(), window, cx);
            let [change]: [ScriptChange; 1] = changes(&mut probe.1).try_into().unwrap();
            assert_eq!(change.action, restart);
            assert_eq!(change.session, current.session);
            assert_eq!(Some(change.node), current.node);
        });
    });
}

fn live_run(id: TerminalId, read: ScriptRead, script: ScriptName) -> TerminalInfo {
    TerminalInfo::new(
        id,
        TerminalPlace::Session {
            session: read.session,
        },
        "fixture".into(),
        TerminalKind::Script {
            script,
            command: "fixture-checks".parse().unwrap(),
        },
        chrono::DateTime::UNIX_EPOCH,
    )
}

fn script_list(script: &ScriptName) -> ScriptList {
    ScriptList {
        root: "fixture".into(),
        commands: ProjectCommands::Listed {
            setup: Vec::new(),
            teardown: Vec::new(),
            scripts: vec![
                ScriptEntry::new(
                    script.clone(),
                    ScriptKind::Script,
                    "fixture-checks".parse().unwrap(),
                    None,
                    None,
                )
                .unwrap(),
            ],
            terminals: Vec::new(),
            service_ports: None,
            digest: "a".repeat(64).parse().unwrap(),
            approved: true,
            last_approved: None,
        },
        runs: Vec::new(),
    }
}
