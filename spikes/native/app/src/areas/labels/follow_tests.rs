//! The followed reads over the test link: what is asked, and what each
//! answer changes for the manager, the picker and the rows.

use std::time::Duration;

use gpui::TestAppContext;
use vessel_app_link::Link;
use vessel_app_link::labels::{Answer, Command, Event, Request};
use vessel_app_view::connection::{ConnectionContext, ConnectionEpochs, MachineKey};
use vessel_app_view::labels::{Color, HostState, Label, Name};
use vessel_app_view::sessions::HostScope;
use vessel_app_view::{Card, Machine, Reach};
use vessel_proto::registry::{
    RegistryRevision, WorkspaceAutomation, WorkspaceBacking, WorkspaceDescriptor,
    WorkspaceLifecycle, WorkspacePin, WorkspaceVisibility,
};
use vessel_proto::workspace_labels::{CatalogCursor, CatalogList, CatalogMode, CatalogRead};
use vessel_proto::{
    HarnessKind, ProjectId, SessionId, SessionInfo, SessionMode, SessionSpec, WorkspaceId,
    WorkspaceLabelGeneration, WorkspaceLabelSeq,
};

use super::super::fixtures::{install, registry, sent};
use crate::shell::Shell;

const COMMAND_CAPACITY: usize = 8;

fn name(text: &str) -> Name {
    text.parse().unwrap()
}

fn ready() -> Label {
    Label {
        name: name("Ready"),
        color: Color::Sky,
    }
}

fn head() -> CatalogCursor {
    CatalogCursor {
        generation: WorkspaceLabelGeneration::random(),
        after: WorkspaceLabelSeq::new(1),
    }
}

#[gpui::test]
fn sessions_search_uses_the_workspace_title_for_the_admitted_host(cx: &mut TestAppContext) {
    crate::shell::language_tests::init(cx);
    let (link, mut commands) = Link::detached(COMMAND_CAPACITY).unwrap();
    let (shell, cx) = cx.add_window_view(move |window, cx| Shell::with_test_link(window, cx, link));
    let session = SessionId::random();
    let workspace = WorkspaceId::random();
    shell.update_in(cx, |shell, _window, cx| {
        let connection = install(shell);
        shell.labels_follow(cx);
        let _catalog = sent(&mut commands);
        let read = sent(&mut commands);
        let card = history_card(session);
        shell.fleet.machines = vec![Machine {
            reach: Reach::Online,
            node: Some(connection.node()),
            connection_epoch: Some(connection.epoch()),
            sessions: vec![card],
            ..Machine::unreachable("fixture".to_owned(), "unused")
        }];
        let scope = HostScope::All;
        assert!(shell.sessions_history(&scope, "billing").is_empty());
        let mut snapshot = registry(connection.node(), session, workspace);
        let titled = history_workspace(workspace, "Stripe billing");
        snapshot.workspaces = vec![
            WorkspaceDescriptor {
                id: WorkspaceId::random(),
                title: Some("Navigation".parse().unwrap()),
                ..titled.clone()
            },
            titled,
        ];
        shell.labels_answer(
            Event {
                context: connection.clone(),
                ticket: read.ticket,
                answer: Answer::Registry(Ok(Box::new(snapshot))),
            },
            cx,
        );
        let found = shell.sessions_history(&scope, "bulling retry");
        assert_eq!(found.first().unwrap().session, session);
        assert_eq!(found.len(), 1);
        assert!(shell.sessions_history(&scope, "navigation").is_empty());

        // Cached metadata belongs to the old admission until the new one binds.
        let mut epochs = ConnectionEpochs::default();
        let alias = MachineKey::from_book("fixture");
        assert_eq!(
            epochs.admit(alias.clone(), connection.node()).unwrap(),
            connection
        );
        let replacement = epochs.admit(alias, connection.node()).unwrap();
        shell.fleet.machines[0].connection_epoch = Some(replacement.epoch());
        assert!(shell.sessions_history(&scope, "billing").is_empty());
        assert_eq!(shell.sessions_history(&scope, "retry").len(), 1);
    });
}

fn history_card(session: SessionId) -> Card {
    let spec = SessionSpec::new(
        HarnessKind::Codex,
        SessionMode::Structured {
            model: None,
            resume: None,
            options: Vec::new(),
        },
    );
    let when = "2026-11-15T09:00:00Z".parse().unwrap();
    let mut info = SessionInfo::new(session, spec, when);
    info.title = Some("Retry validation".parse().unwrap());
    info.marks.archived_at = Some(when);
    Card::from_session("fixture", &info)
}

fn history_workspace(id: WorkspaceId, title: &str) -> WorkspaceDescriptor {
    let when = "2026-11-15T09:00:00Z".parse().unwrap();
    WorkspaceDescriptor {
        id,
        project: ProjectId::random(),
        path: "/fixture/shared".into(),
        title: Some(title.parse().unwrap()),
        automation: WorkspaceAutomation::Allowed,
        pin: WorkspacePin::Unpinned,
        backing: WorkspaceBacking::Local,
        lifecycle: WorkspaceLifecycle::Archived { at: when },
        visibility: WorkspaceVisibility::Foreground,
        created_at: when,
        revision: RegistryRevision::ZERO,
    }
}

#[gpui::test]
fn a_capable_host_is_followed_and_its_answers_reach_the_rows(cx: &mut TestAppContext) {
    crate::shell::language_tests::init(cx);
    let (link, mut commands) = Link::detached(COMMAND_CAPACITY).unwrap();
    let (shell, cx) = cx.add_window_view(move |window, cx| Shell::with_test_link(window, cx, link));
    let session = SessionId::random();
    let workspace = WorkspaceId::random();
    let cursor = head();
    shell.update_in(cx, |shell, _window, cx| {
        let connection = install(shell);
        shell.labels_follow(cx);
        let list = sent(&mut commands);
        assert!(matches!(
            list.ask,
            Command::List {
                cursor: None,
                read: CatalogRead::Now
            }
        ));
        let read = sent(&mut commands);
        assert!(matches!(read.ask, Command::Registry { changed_from: None }));
        assert!(commands.try_recv().is_err(), "one read of each out");
        // An answer to another request changes nothing.
        let stale = Event {
            context: connection.clone(),
            ticket: shell.areas.labels.tickets.issue().unwrap(),
            answer: Answer::Listed(Ok(CatalogList {
                data: CatalogMode::Snapshot { labels: Vec::new() },
                head: cursor,
            })),
        };
        shell.labels_answer(stale, cx);
        assert_eq!(shell.areas.labels.hosts[0].state, HostState::Loading);
        shell.labels_answer(
            Event {
                context: connection.clone(),
                ticket: list.ticket,
                answer: Answer::Listed(Ok(CatalogList {
                    data: CatalogMode::Snapshot {
                        labels: vec![ready()],
                    },
                    head: cursor,
                })),
            },
            cx,
        );
        let host = &shell.areas.labels.hosts[0];
        assert_eq!(host.state, HostState::Online);
        assert_eq!(host.catalog.get(&name("Ready")), Some(&ready()));
        shell.labels_answer(
            Event {
                context: connection.clone(),
                ticket: read.ticket,
                answer: Answer::Registry(Ok(Box::new(registry(
                    connection.node(),
                    session,
                    workspace,
                )))),
            },
            cx,
        );
        let row = shell.areas.labels.row("fixture", session, None).unwrap();
        assert_eq!(row.workspace, workspace);
        assert_eq!(row.labels, [ready()]);
        assert!(row.writable);
        assert!(
            shell
                .areas
                .labels
                .row("fixture", SessionId::random(), None)
                .is_none()
        );
    });
    // After the quiet pause, each read waits from where its answer left off.
    cx.executor().advance_clock(Duration::from_secs(2));
    cx.run_until_parked();
    let next = sent(&mut commands);
    let mut waiting = [next.ask, sent(&mut commands).ask];
    waiting.sort_by_key(|ask| matches!(ask, Command::Registry { .. }));
    assert!(matches!(
        waiting[0],
        Command::List {
            cursor: Some(from),
            read: CatalogRead::Observe
        } if from == cursor
    ));
    assert!(matches!(
        waiting[1],
        Command::Registry {
            changed_from: Some(_)
        }
    ));
}

#[gpui::test]
fn an_older_peer_stops_the_reads_and_says_unsupported(cx: &mut TestAppContext) {
    crate::shell::language_tests::init(cx);
    let (link, mut commands) = Link::detached(COMMAND_CAPACITY).unwrap();
    let (shell, cx) = cx.add_window_view(move |window, cx| Shell::with_test_link(window, cx, link));
    shell.update_in(cx, |shell, _window, cx| {
        let connection = install(shell);
        shell.labels_follow(cx);
        let list = sent(&mut commands);
        let _registry = sent(&mut commands);
        shell.labels_answer(
            Event {
                context: connection,
                ticket: list.ticket,
                answer: Answer::Listed(Err(vessel_app_view::labels::Failure::Unsupported)),
            },
            cx,
        );
        assert_eq!(shell.areas.labels.hosts[0].state, HostState::Unsupported);
        // The fleet binds the same admission again: still Unsupported, not
        // a Loading that nothing will settle.
        shell.areas.labels.hosts[0].state = HostState::Loading;
        shell.labels_follow(cx);
        assert_eq!(shell.areas.labels.hosts[0].state, HostState::Unsupported);
    });
    cx.executor().advance_clock(Duration::from_secs(30));
    cx.run_until_parked();
    assert!(commands.try_recv().is_err(), "no catalog read again");
}

#[gpui::test]
fn a_row_s_labels_item_opens_the_picker_on_its_registry_workspace(cx: &mut TestAppContext) {
    crate::shell::language_tests::init(cx);
    let (link, mut commands) = Link::detached(COMMAND_CAPACITY).unwrap();
    let (shell, cx) = cx.add_window_view(move |window, cx| Shell::with_test_link(window, cx, link));
    let session = SessionId::random();
    let workspace = WorkspaceId::random();
    shell.update_in(cx, |shell, window, cx| {
        let connection = install(shell);
        shell.labels_follow(cx);
        let _list = sent(&mut commands);
        let read = sent(&mut commands);
        shell.labels_answer(
            Event {
                context: connection.clone(),
                ticket: read.ticket,
                answer: Answer::Registry(Ok(Box::new(registry(
                    connection.node(),
                    session,
                    workspace,
                )))),
            },
            cx,
        );
        assert!(shell.labels_row_picker(
            "fixture",
            session,
            None,
            crate::areas::labels::PickerPlace::Beside,
            window,
            cx,
        ));
        let target = shell.areas.labels.picker_target().unwrap();
        assert_eq!(target.workspace(), workspace);
        assert_eq!(target.connection(), &connection);
        // A committed assignment shows on the row at once.
        let ticket = shell.areas.labels.tickets.issue().unwrap();
        shell.labels_answer(
            Event {
                context: connection,
                ticket,
                answer: Answer::Assigned {
                    workspace,
                    name: name("Blocked"),
                    result: Ok(vec![name("Ready"), name("Blocked")]),
                },
            },
            cx,
        );
        let row = shell.areas.labels.row("fixture", session, None).unwrap();
        let names: Vec<Name> = row.labels.into_iter().map(|label| label.name).collect();
        assert_eq!(names, [name("Ready"), name("Blocked")]);
    });
}

/// The host loaded (a snapshot at `cursor`) and its catalog read asked
/// again, waiting from `cursor`; the registry read left out.
fn loaded(
    shell: &gpui::Entity<Shell>,
    cx: &mut gpui::VisualTestContext,
    commands: &mut tokio::sync::mpsc::Receiver<vessel_app_link::Command>,
    cursor: CatalogCursor,
) -> (ConnectionContext, Request) {
    let connection = shell.update_in(cx, |shell, _window, cx| {
        let connection = install(shell);
        shell.labels_follow(cx);
        let list = sent(commands);
        let _registry = sent(commands);
        shell.labels_answer(
            Event {
                context: connection.clone(),
                ticket: list.ticket,
                answer: Answer::Listed(Ok(CatalogList {
                    data: CatalogMode::Snapshot {
                        labels: vec![ready()],
                    },
                    head: cursor,
                })),
            },
            cx,
        );
        connection
    });
    cx.executor().advance_clock(Duration::from_secs(2));
    cx.run_until_parked();
    (connection, sent(commands))
}

#[gpui::test]
fn a_gap_in_the_catalog_reads_a_snapshot_at_once_and_stays_loading(cx: &mut TestAppContext) {
    crate::shell::language_tests::init(cx);
    let (link, mut commands) = Link::detached(COMMAND_CAPACITY).unwrap();
    let (shell, cx) = cx.add_window_view(move |window, cx| Shell::with_test_link(window, cx, link));
    let cursor = head();
    let (connection, waiting) = loaded(&shell, cx, &mut commands, cursor);
    shell.update_in(cx, |shell, _window, cx| {
        // Changes from another cursor than the host's: a gap.
        let elsewhere = CatalogCursor {
            generation: WorkspaceLabelGeneration::random(),
            after: WorkspaceLabelSeq::new(7),
        };
        shell.labels_answer(
            Event {
                context: connection,
                ticket: waiting.ticket,
                answer: Answer::Listed(Ok(CatalogList {
                    data: CatalogMode::Changes {
                        from: elsewhere,
                        updates: Vec::new(),
                    },
                    head: elsewhere,
                })),
            },
            cx,
        );
        assert_eq!(shell.areas.labels.hosts[0].state, HostState::Loading);
    });
    // At once: no quiet pause before the snapshot.
    cx.executor().advance_clock(Duration::from_millis(1));
    cx.run_until_parked();
    assert!(matches!(
        sent(&mut commands).ask,
        Command::List {
            cursor: None,
            read: CatalogRead::Now
        }
    ));
}

#[gpui::test]
fn reads_that_come_back_at_once_with_nothing_back_off(cx: &mut TestAppContext) {
    crate::shell::language_tests::init(cx);
    let (link, mut commands) = Link::detached(COMMAND_CAPACITY).unwrap();
    let (shell, cx) = cx.add_window_view(move |window, cx| Shell::with_test_link(window, cx, link));
    let cursor = head();
    let (connection, waiting) = loaded(&shell, cx, &mut commands, cursor);
    shell.update_in(cx, |shell, _window, cx| {
        // No wait share: the waiting read answers at once, unchanged.
        shell.labels_answer(
            Event {
                context: connection,
                ticket: waiting.ticket,
                answer: Answer::Listed(Ok(CatalogList {
                    data: CatalogMode::Changes {
                        from: cursor,
                        updates: Vec::new(),
                    },
                    head: cursor,
                })),
            },
            cx,
        );
    });
    // Not after the quiet second: the pause doubled.
    cx.executor().advance_clock(Duration::from_millis(1500));
    cx.run_until_parked();
    assert!(commands.try_recv().is_err());
    cx.executor().advance_clock(Duration::from_secs(1));
    cx.run_until_parked();
    assert!(matches!(
        sent(&mut commands).ask,
        Command::List {
            cursor: Some(_),
            read: CatalogRead::Observe
        }
    ));
}
