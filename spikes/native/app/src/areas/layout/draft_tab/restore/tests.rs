//! Open the real sidebar session with saved tabs and no mounted draft editor.
use super::*;
use crate::{areas::labels::fixtures, shell::language_tests};
use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext};
use vessel_app_kit::ui::px;
use vessel_app_link::{Command, Link, labels::Request, sessions::Access};
use vessel_app_view::board::CardDetail;
use vessel_app_view::composer::drafts::DraftKey;
use vessel_app_view::connection::{ConnectionEpochs, MachineKey};
use vessel_app_view::layout::{
    AgentRole, DraftId, HostAlias, Layout, LayoutMode, OpenIntent, Placement, RememberedLayout,
};
use vessel_app_view::{Attention, Card, Phrase};
use vessel_proto::registry::{RegistrySnapshot, WorkspaceMembership, WorkspaceResource};
use vessel_proto::{NodeId, SessionId, WorkspaceId};

#[cfg(not(target_arch = "wasm32"))]
mod receipt;

struct Cold {
    commands: fixtures::Sent,
    epochs: ConnectionEpochs,
    snapshot: RegistrySnapshot,
    request: Request,
    host: LayoutKey,
    session: SessionId,
    agent: TabId,
    tab: TabId,
    reference: WorkspaceDraftRef,
}

fn remembered(
    shell: &mut Shell,
    host: &LayoutKey,
    session: SessionId,
    reference: WorkspaceDraftRef,
) -> (TabId, TabId) {
    let mut layout = Layout::default();
    let agent = layout
        .open(
            Target::Agent(session),
            OpenIntent::New,
            Placement::Focused,
            AgentRole::Unknown,
            LayoutMode::SplitPanes,
        )
        .unwrap();
    let draft = layout
        .open(
            Target::WorkspaceDraft(reference),
            OpenIntent::New,
            Placement::Focused,
            AgentRole::Unknown,
            LayoutMode::SplitPanes,
        )
        .unwrap();
    shell.prefs.layouts = vec![RememberedLayout::new(host.clone(), &layout)];
    let _kept = shell.areas.composer.drafts.keep(
        DraftKey::from(reference),
        "saved draft text",
        chrono::Utc::now(),
    );
    (agent, draft)
}

fn fixture(cx: &mut TestAppContext) -> (Entity<Shell>, &mut VisualTestContext, Cold) {
    language_tests::init(cx);
    let (link, mut commands) = Link::detached(32).unwrap();
    let (shell, cx) = cx.add_window_view(move |window, cx| {
        let mut shell = Shell::with_test_link(window, cx, link);
        assert!(shell.fixture_hide_sidebar_usage().is_some());
        shell
    });
    let session = SessionId::random();
    let reference = WorkspaceDraftRef {
        node: NodeId::random(),
        workspace: WorkspaceId::random(),
        draft: DraftId::random(),
    };
    let host = LayoutKey::Session {
        machine: HostAlias::parse("fixture").unwrap(),
        session,
    };
    let mut epochs = ConnectionEpochs::default();
    let original = epochs
        .admit(MachineKey::from_book("fixture"), reference.node)
        .unwrap();
    let mut snapshot = fixtures::active_registry(reference.node, reference.workspace);
    snapshot.memberships.push(WorkspaceMembership {
        workspace: reference.workspace,
        resource: WorkspaceResource::Session { session },
    });

    let (request, agent, tab) = shell.update_in(cx, |shell, _window, cx| {
        let request = fixtures::bind_registry(shell, &mut commands, &original, cx);
        shell.prefs.settings.sidebar.group = vessel_app_view::prefs::Grouping::Machine;
        let machine = shell.fleet.machines.first_mut().unwrap();
        machine.protocol = Some(vessel_proto::PROTOCOL_VERSION);
        machine.sessions.push(Card {
            session,
            structured: true,
            live: true,
            title: "Saved conversation".into(),
            machine: "fixture".into(),
            agent: "Fixture".into(),
            lane: None,
            phrase: Phrase::Starting,
            attention: Attention::AtRest,
            at: chrono::Utc::now(),
            detail: CardDetail::default(),
        });
        let (agent, tab) = remembered(shell, &host, session, reference);
        (request, agent, tab)
    });
    cx.simulate_resize(gpui::size(px(1280.0), px(900.0)));
    cx.run_until_parked();
    (
        shell,
        cx,
        Cold {
            commands,
            epochs,
            snapshot,
            request,
            host,
            session,
            agent,
            tab,
            reference,
        },
    )
}

fn open_session(shell: &Entity<Shell>, cx: &mut VisualTestContext, state: &mut Cold) {
    let row = cx.debug_bounds("sidebar-session-row").unwrap();
    cx.simulate_click(row.center(), Modifiers::none());
    cx.run_until_parked();
    shell.read_with(cx, |shell, _cx| {
        assert_eq!(
            shell.areas.session.open.as_ref().unwrap().session,
            state.session
        );
        assert!(
            shell
                .workspace_draft_field(&state.reference.workspace_key(), state.reference.draft)
                .is_none()
        );
        assert_eq!(
            shell
                .areas
                .composer
                .drafts
                .text(DraftKey::from(state.reference)),
            "saved draft text"
        );
        assert!(shell.layout_tab_matches(
            &state.host,
            state.tab,
            &Target::WorkspaceDraft(state.reference)
        ));
        assert_eq!(
            shell.areas.layout.remembered_draft.as_ref().unwrap().tab,
            state.tab
        );
        assert!(shell.composer_destination().is_none());
    });
    // Reopening an existing session issues passive reads and its usual follow.
    for _ in 0..2 {
        let next = state.commands.try_recv();
        let Ok(Command::SessionAccess(Access::Read { binding, .. })) = next else {
            panic!("expected an ordinary read for the reopened session, got {next:?}");
        };
        assert_eq!(binding.address.node, state.reference.node);
        assert_eq!(binding.address.session, state.session);
    }
    let Ok(Command::SessionAccess(Access::Follow(binding))) = state.commands.try_recv() else {
        panic!("expected the ordinary session follow");
    };
    assert_eq!(binding.address.node, state.reference.node);
    assert_eq!(binding.address.session, state.session);
    let _saved_selection = restore_trace_saved_layout(state);
}

/// The restore trace can include a cached read for the same session's usage
/// card and a local checkpoint. Every other command still fails the fixture.
fn restore_trace_saved_layout(state: &mut Cold) -> bool {
    let mut saved_selection = false;
    while let Ok(command) = state.commands.try_recv() {
        if let Command::Usage(vessel_app_link::usage::Ask::Session { request, refresh }) = command {
            assert_eq!(request.selection.machine, state.request.context);
            assert_eq!(request.selection.session, state.session);
            assert_eq!(refresh, vessel_proto::limits::LimitRefresh::Cached);
        } else if matches!(command, Command::SavePrefs(_)) {
            saved_selection = true;
        } else {
            assert!(
                matches!(
                    command,
                    Command::SaveDrafts(_) | Command::SaveRememberedPrefs(_)
                ),
                "unexpected command during workspace restoration: {command:?}"
            );
        }
    }
    saved_selection
}

fn deliver(shell: &Entity<Shell>, cx: &mut VisualTestContext, state: &Cold) {
    shell.update_in(cx, |shell, _window, cx| {
        fixtures::answer_registry(shell, state.request.clone(), state.snapshot.clone(), cx);
    });
    cx.run_until_parked();
    // The test backend draws pending views but has no platform frame loop.
    // Advance the actual app callback that runs after registry admission.
    cx.update(|window, cx| {
        let _ran = window.simulate_next_frame(cx);
        window.draw(cx).clear(cx);
    });
    cx.run_until_parked();
}

#[cfg(not(target_arch = "wasm32"))]
mod checkpoint;
mod start;

#[gpui::test]
fn reopening_from_sidebar_restores_selected_draft_when_original_registry_arrives(
    cx: &mut TestAppContext,
) {
    let (shell, cx, mut state) = fixture(cx);
    open_session(&shell, cx, &mut state);
    deliver(&shell, cx, &state);
    assert!(cx.debug_bounds("workspace-draft-panel").is_some());
    cx.update(|window, cx| {
        let shell = shell.read(cx);
        let field = shell
            .workspace_draft_field(&state.reference.workspace_key(), state.reference.draft)
            .unwrap();
        assert_eq!(field.text(cx), "saved draft text");
        assert!(field.focus_handle(cx).is_focused(window));
        assert_eq!(
            shell.layout_selected_tab(&state.host, window),
            Some((state.tab, Target::WorkspaceDraft(state.reference)))
        );
        assert_eq!(
            shell.composer_destination(),
            Some(DraftKey::from(state.reference))
        );
    });
    assert!(
        !restore_trace_saved_layout(&mut state),
        "restore keeps the selected layout"
    );
}

#[gpui::test]
fn reopened_draft_refuses_registry_from_a_replacement_epoch(cx: &mut TestAppContext) {
    let (shell, cx, mut state) = fixture(cx);
    open_session(&shell, cx, &mut state);
    shell.update_in(cx, |shell, _window, cx| {
        let replacement = state
            .epochs
            .admit(MachineKey::from_book("fixture"), state.reference.node)
            .unwrap();
        let request = fixtures::bind_registry(shell, &mut state.commands, &replacement, cx);
        fixtures::answer_registry(shell, state.request.clone(), state.snapshot.clone(), cx);
        fixtures::answer_registry(shell, request, state.snapshot.clone(), cx);
    });
    cx.run_until_parked();
    assert!(cx.debug_bounds("workspace-draft-panel").is_none());
    shell.read_with(cx, |shell, _cx| {
        assert!(shell.composer_destination().is_none());
        assert!(
            shell
                .workspace_draft_field(&state.reference.workspace_key(), state.reference.draft)
                .is_none()
        );
        assert_eq!(
            shell
                .areas
                .composer
                .drafts
                .text(DraftKey::from(state.reference)),
            "saved draft text"
        );
    });
    assert!(state.commands.try_recv().is_err());
}

#[gpui::test]
fn selecting_the_session_tab_supersedes_waiting_draft_restore(cx: &mut TestAppContext) {
    let (shell, cx, mut state) = fixture(cx);
    open_session(&shell, cx, &mut state);
    let bounds = shell.read_with(cx, |shell, _cx| {
        shell.areas.layout.tab_place(state.agent).get().unwrap()
    });
    cx.simulate_click(bounds.center(), Modifiers::none());
    cx.run_until_parked();
    deliver(&shell, cx, &state);
    assert!(cx.debug_bounds("workspace-draft-panel").is_none());
    cx.update(|window, cx| {
        let shell = shell.read(cx);
        assert_eq!(
            shell.layout_selected_tab(&state.host, window),
            Some((state.agent, Target::Agent(state.session)))
        );
        assert!(
            shell
                .workspace_draft_field(&state.reference.workspace_key(), state.reference.draft)
                .is_none()
        );
    });
    assert!(
        restore_trace_saved_layout(&mut state),
        "explicit tab selection saves the layout"
    );
}
