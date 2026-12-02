//! A followed host for tests outside the area: a session row whose
//! registry workspace has a label, as the host's first reads leave it.

use vessel_app_kit::ui::App;
use vessel_app_link::labels::{Answer, Event, Request};
use vessel_app_view::connection::{ConnectionContext, ConnectionEpochs, MachineKey};
use vessel_app_view::labels::{Catalog, Color, Host, HostState, Label};
use vessel_app_view::{Machine, Reach, machine_book};
use vessel_proto::registry::{
    RegistryRevision, RegistrySnapshot, WorkspaceAutomation, WorkspaceBacking, WorkspaceDescriptor,
    WorkspaceLifecycle, WorkspaceMembership, WorkspacePin, WorkspaceResource, WorkspaceVisibility,
};
use vessel_proto::workspace_labels::{
    CatalogCursor, CatalogList, CatalogMode, WorkspaceLabelAssignments,
};
use vessel_proto::{
    NodeId, ProjectId, SessionId, WorkspaceId, WorkspaceLabelGeneration, WorkspaceLabelSeq,
};

use crate::shell::Shell;

/// The commands a test link sent.
pub(crate) type Sent = tokio::sync::mpsc::Receiver<vessel_app_link::Command>;

/// A host on protocol 28 that has not loaded yet, as a bind leaves it.
pub(crate) fn install(shell: &mut Shell) -> ConnectionContext {
    let connection = ConnectionEpochs::default()
        .admit(MachineKey::from_book("fixture"), NodeId::random())
        .unwrap();
    shell.areas.labels.hosts = vec![Host {
        key: connection.node(),
        route: machine_book::Name::parse("fixture").unwrap(),
        connection: Some(connection.clone()),
        state: HostState::Loading,
        catalog: Catalog::default(),
    }];
    connection
}

/// The next command the area sent: a labels request.
pub(crate) fn sent(commands: &mut Sent) -> Request {
    let Ok(vessel_app_link::Command::Labels(request)) = commands.try_recv() else {
        panic!("expected a labels request");
    };
    request
}

/// A registry placing `session` in `workspace`, labelled Ready.
pub(crate) fn registry(
    node: NodeId,
    session: SessionId,
    workspace: WorkspaceId,
) -> RegistrySnapshot {
    RegistrySnapshot {
        labels: vec![WorkspaceLabelAssignments {
            workspace,
            labels: vec!["Ready".parse().unwrap()],
        }],
        node,
        revision: RegistryRevision::ZERO.next().unwrap(),
        workspaces: Vec::new(),
        memberships: vec![WorkspaceMembership {
            workspace,
            resource: WorkspaceResource::Session { session },
        }],
    }
}

/// Announce one admitted machine through the real fleet-to-registry follow.
pub(crate) fn bind_registry(
    shell: &mut Shell,
    commands: &mut Sent,
    connection: &ConnectionContext,
    cx: &mut gpui::Context<'_, Shell>,
) -> Request {
    shell.fleet.machines = vec![Machine {
        node: Some(connection.node()),
        connection_epoch: Some(connection.epoch()),
        protocol: vessel_proto::workspace_labels::WORKSPACE_LABELS,
        reach: Reach::Online,
        ..Machine::unreachable(connection.machine().as_str().to_owned(), "unused")
    }];
    shell.labels_fleet(cx);
    let _catalog = sent(commands);
    let request = sent(commands);
    assert_eq!(&request.context, connection);
    assert!(matches!(
        request.ask,
        vessel_app_link::labels::Command::Registry { .. }
    ));
    request
}

/// Empty but registered placements are sufficient to admit a draft.
pub(crate) fn active_registry(node: NodeId, workspace: WorkspaceId) -> RegistrySnapshot {
    let revision = RegistryRevision::ZERO.next().unwrap();
    let when = "2026-11-15T09:00:00Z".parse().unwrap();
    RegistrySnapshot {
        node,
        revision,
        labels: Vec::new(),
        memberships: Vec::new(),
        workspaces: vec![WorkspaceDescriptor {
            id: workspace,
            project: ProjectId::random(),
            path: "/synthetic/project".into(),
            title: None,
            automation: WorkspaceAutomation::Allowed,
            pin: WorkspacePin::Unpinned,
            backing: WorkspaceBacking::Local,
            lifecycle: WorkspaceLifecycle::Active,
            visibility: WorkspaceVisibility::Foreground,
            created_at: when,
            revision,
        }],
    }
}

/// Settle the exact registry request through the production event handler.
pub(crate) fn answer_registry(
    shell: &mut Shell,
    request: Request,
    snapshot: RegistrySnapshot,
    cx: &mut gpui::Context<'_, Shell>,
) {
    shell.labels_answer(
        Event {
            context: request.context,
            ticket: request.ticket,
            answer: Answer::Registry(Ok(Box::new(snapshot))),
        },
        cx,
    );
}

/// Machine "fixture" followed, its catalog and registry read (online):
/// `session`'s row is in `workspace`, labelled Ready, and its Labels item
/// opens the picker.
pub(crate) fn followed_session(
    shell: &mut Shell,
    commands: &mut Sent,
    session: SessionId,
    workspace: WorkspaceId,
    cx: &mut gpui::Context<'_, Shell>,
) -> ConnectionContext {
    let connection = install(shell);
    shell.labels_follow(cx);
    let list = sent(commands);
    let read = sent(commands);
    let ready = Label {
        name: "Ready".parse().unwrap(),
        color: Color::Sky,
    };
    shell.labels_answer(
        Event {
            context: connection.clone(),
            ticket: list.ticket,
            answer: Answer::Listed(Ok(CatalogList {
                data: CatalogMode::Snapshot {
                    labels: vec![ready],
                },
                head: CatalogCursor {
                    generation: WorkspaceLabelGeneration::random(),
                    after: WorkspaceLabelSeq::new(1),
                },
            })),
        },
        cx,
    );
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
    connection
}

/// What is typed in the open picker's search.
pub(crate) fn picker_query(shell: &Shell, cx: &App) -> String {
    shell.areas.labels.picker_combo.query(cx)
}

/// The host's answer to `request`, an assignment that made its label.
pub(crate) fn assigned(request: Request) -> Event {
    let vessel_app_link::labels::Command::Assign {
        workspace, label, ..
    } = request.ask
    else {
        panic!("create and assignment share one operation");
    };
    Event {
        context: request.context,
        ticket: request.ticket,
        answer: Answer::Assigned {
            workspace,
            name: label.name,
            result: Ok(Vec::new()),
        },
    }
}
