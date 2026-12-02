//! Hit-test the real pane menu and tab strip with a synthetic admitted registry.
use super::*;
use crate::areas::labels::fixtures;
use gpui::VisualTestContext;
use vessel_app_link::{Command, Link, sessions::Binding};
use vessel_app_view::composer::drafts::DraftKey;
use vessel_app_view::connection::{ConnectionContext, ConnectionEpochs, MachineKey};
use vessel_app_view::layout::{TabId, WorkspaceDraftRef};
use vessel_app_view::machine_book::Name;
use vessel_app_view::sessions::SessionAddress;
use vessel_proto::registry::{RegistrySnapshot, WorkspaceMembership, WorkspaceResource};
use vessel_proto::{NodeId, WorkspaceId};

struct RegistryFixture {
    commands: fixtures::Sent,
    epochs: ConnectionEpochs,
    snapshot: RegistrySnapshot,
    session: SessionId,
}

impl RegistryFixture {
    fn bind(&mut self, shell: &mut Shell, cx: &mut Context<'_, Shell>) -> ConnectionContext {
        let connection = self
            .epochs
            .admit(MachineKey::from_book("fixture"), self.snapshot.node)
            .unwrap();
        let request = fixtures::bind_registry(shell, &mut self.commands, &connection, cx);
        fixtures::answer_registry(shell, request, self.snapshot.clone(), cx);
        connection
    }

    fn check_local_only(&mut self) {
        while let Ok(command) = self.commands.try_recv() {
            assert!(
                matches!(command, Command::SavePrefs(_) | Command::SaveDrafts(_)),
                "unexpected command {command:?}"
            );
        }
    }
}

fn admitted(cx: &mut TestAppContext) -> (Entity<Probe>, &mut VisualTestContext, RegistryFixture) {
    language_tests::init(cx);
    let (link, commands) = Link::detached(32).unwrap();
    let (probe, cx) = cx.add_window_view(move |window, cx| {
        Probe(cx.new(|cx| Shell::with_test_link(window, cx, link)))
    });
    let node = NodeId::random();
    let workspace = WorkspaceId::random();
    let session = SessionId::random();
    let mut snapshot = fixtures::active_registry(node, workspace);
    snapshot.memberships = vec![WorkspaceMembership {
        workspace,
        resource: WorkspaceResource::Session { session },
    }];
    let mut state = RegistryFixture {
        commands,
        epochs: ConnectionEpochs::default(),
        snapshot,
        session,
    };
    probe.update(cx, |probe, cx| {
        probe.0.update(cx, |shell, cx| {
            let connection = state.bind(shell, cx);
            shell.route = Route::Session;
            shell.areas.session.open = Some(Open {
                machine: "fixture".to_owned(),
                session,
                title: "Original conversation".to_owned(),
                agent: "fixture".to_owned(),
                structured: true,
                live: true,
                archived_at: None,
                binding: Some(Binding::for_address(
                    Name::parse("fixture").unwrap(),
                    SessionAddress {
                        node: connection.node(),
                        session,
                    },
                )),
            });
            cx.notify();
        });
    });
    cx.simulate_resize(gpui::size(px(1280.0), px(900.0)));
    cx.run_until_parked();
    (probe, cx, state)
}

fn open_plus(probe: &Entity<Probe>, cx: &mut VisualTestContext) {
    let button = probe.read_with(cx, |probe, cx| place(probe.0.read(cx), Control::New));
    cx.simulate_click(button.center(), Modifiers::none());
    cx.run_until_parked();
}

fn click_agent_row(cx: &mut VisualTestContext) {
    let agent = cx.debug_bounds("menu-row-0").unwrap();
    cx.simulate_click(agent.center(), Modifiers::none());
    cx.run_until_parked();
}

fn selected(shell: &Shell) -> (TabId, Target) {
    let context = shell.layout_action_context().unwrap();
    let (tab, target) = context.selected().unwrap();
    (tab, target.clone())
}

fn select_tab(probe: &Entity<Probe>, cx: &mut VisualTestContext, tab: TabId) {
    let bounds = probe.read_with(cx, |probe, cx| {
        probe.0.read(cx).areas.layout.tab_place(tab).get().unwrap()
    });
    cx.simulate_click(bounds.center(), Modifiers::none());
    cx.run_until_parked();
}

fn opened_draft(
    probe: &Entity<Probe>,
    cx: &mut VisualTestContext,
    state: &RegistryFixture,
) -> (TabId, WorkspaceDraftRef) {
    open_plus(probe, cx);
    click_agent_row(cx);
    assert!(cx.debug_bounds("workspace-draft-panel").is_some());
    probe.read_with(cx, |probe, cx| {
        let shell = probe.0.read(cx);
        assert_eq!(shell.route, Route::Session);
        let (tab, Target::WorkspaceDraft(reference)) = selected(shell) else {
            panic!("Agent must select the real workspace draft tab");
        };
        assert_eq!(reference.node, state.snapshot.node);
        assert_eq!(
            reference.workspace,
            state.snapshot.workspaces.first().unwrap().id
        );
        assert_eq!(
            shell.composer_destination(),
            Some(DraftKey::from(reference))
        );
        assert!(
            shell
                .workspace_draft_admission(&reference.workspace_key(), reference.draft)
                .is_some()
        );
        (tab, reference)
    })
}

#[gpui::test]
fn pane_agent_opens_admitted_workspace_draft_and_reselects_its_text(cx: &mut TestAppContext) {
    let (probe, cx, mut state) = admitted(cx);
    let agent = probe.read_with(cx, |probe, cx| selected(probe.0.read(cx)).0);
    let (tab, reference) = opened_draft(&probe, cx, &state);
    cx.update(|window, cx| {
        let shell = probe.read(cx).0.read(cx);
        let field = shell
            .workspace_draft_field(&reference.workspace_key(), reference.draft)
            .unwrap();
        assert!(field.focus_handle(cx).is_focused(window));
    });
    cx.simulate_keystrokes("x");
    cx.run_until_parked();
    select_tab(&probe, cx, agent);
    probe.read_with(cx, |probe, cx| {
        let shell = probe.0.read(cx);
        assert_eq!(selected(shell), (agent, Target::Agent(state.session)));
        assert_eq!(
            shell.composer_destination(),
            Some(DraftKey::Session {
                session: state.session
            })
        );
    });
    select_tab(&probe, cx, tab);
    cx.update(|window, cx| {
        let shell = probe.read(cx).0.read(cx);
        let field = shell
            .workspace_draft_field(&reference.workspace_key(), reference.draft)
            .unwrap();
        assert_eq!(selected(shell), (tab, Target::WorkspaceDraft(reference)));
        assert_eq!(field.text(cx), "x");
        assert!(field.focus_handle(cx).is_focused(window));
    });
    state.check_local_only();
}

#[gpui::test]
fn workspace_draft_tab_refuses_retired_admission_without_losing_edits(cx: &mut TestAppContext) {
    let (probe, cx, mut state) = admitted(cx);
    let agent = probe.read_with(cx, |probe, cx| selected(probe.0.read(cx)).0);
    let (tab, reference) = opened_draft(&probe, cx, &state);
    cx.simulate_keystrokes("x");
    cx.run_until_parked();
    select_tab(&probe, cx, agent);
    open_plus(&probe, cx);
    state.check_local_only();
    // The same workspace and node answer under a new Link epoch. A menu
    // opened on the old admission must still refuse its pending action.
    probe.update(cx, |probe, cx| {
        probe.0.update(cx, |shell, cx| {
            let _replacement = state.bind(shell, cx);
        });
    });
    cx.run_until_parked();
    click_agent_row(cx);
    select_tab(&probe, cx, tab);
    probe.read_with(cx, |probe, cx| {
        let shell = probe.0.read(cx);
        assert_eq!(selected(shell), (agent, Target::Agent(state.session)));
        assert!(
            shell
                .workspace_draft_admission(&reference.workspace_key(), reference.draft)
                .is_none()
        );
        assert_eq!(
            shell
                .workspace_draft_field(&reference.workspace_key(), reference.draft)
                .unwrap()
                .text(cx),
            "x"
        );
        assert_eq!(
            with_layout(shell, |layout| Ok(layout.tabs().count())).unwrap(),
            2
        );
    });
    assert!(cx.debug_bounds("workspace-draft-panel").is_none());
    state.check_local_only();
}

#[gpui::test]
fn selecting_a_remembered_workspace_draft_hydrates_its_own_kept_text(cx: &mut TestAppContext) {
    let (probe, cx, mut state) = admitted(cx);
    let reference = WorkspaceDraftRef {
        node: state.snapshot.node,
        workspace: state.snapshot.workspaces.first().unwrap().id,
        draft: vessel_app_view::layout::DraftId::random(),
    };
    let stored = DraftKey::from(reference);
    let tab = probe.update_in(cx, |probe, window, cx| {
        probe.0.update(cx, |shell, cx| {
            // A remembered presentation and kept text are independent. A
            // fresh window does not have the old editor or its epoch.
            let _kept = shell.areas.composer.drafts.keep(
                stored,
                "stored workspace text",
                chrono::Utc::now(),
            );
            let host = crate::areas::layout::current_key(shell).unwrap();
            assert!(
                shell
                    .workspace_draft_field(&reference.workspace_key(), reference.draft)
                    .is_none()
            );
            shell
                .layout_open_target(
                    &host,
                    Target::WorkspaceDraft(reference),
                    OpenIntent::Background,
                    Placement::Focused,
                    window,
                    cx,
                )
                .unwrap()
        })
    });
    cx.run_until_parked();
    select_tab(&probe, cx, tab);
    assert!(cx.debug_bounds("workspace-draft-panel").is_some());
    probe.read_with(cx, |probe, cx| {
        let shell = probe.0.read(cx);
        assert_eq!(shell.composer_destination(), Some(stored));
        assert_eq!(
            shell
                .workspace_draft_field(&reference.workspace_key(), reference.draft)
                .unwrap()
                .text(cx),
            "stored workspace text"
        );
        assert!(shell.areas.composer.drafts.text(DraftKey::New).is_empty());
    });
    state.check_local_only();
}
