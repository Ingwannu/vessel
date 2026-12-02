//! Typed registry answers and retained editors exercise the destination cut.
use super::*;
use std::time::Duration;
use vessel_app_link::{Command, labels};
use vessel_app_view::composer::context::{ContextAttachment, Selection, WorkspaceFile};
use vessel_proto::WorktreeId;
use vessel_proto::registry::{
    RegistrySnapshot, WorkspaceBacking, WorkspaceDescriptor, WorkspaceLifecycle,
};
use vessel_proto::workspace::WorkspaceRoot;

fn chat(node: NodeId, workspace: WorkspaceId, text: &str) -> DraftSeed {
    let destination = DraftDestination {
        machine: Name::parse("fixture").unwrap(),
        node,
    };
    DraftSeed {
        launch: Launch::Chat,
        ..seed(destination, workspace, text)
    }
}

fn next_registry(commands: &mut fixtures::Sent) -> labels::Request {
    loop {
        let command = commands.try_recv().unwrap();
        if let Command::Labels(request) = command {
            assert!(matches!(request.ask, labels::Command::Registry { .. }));
            return request;
        }
        assert!(
            matches!(command, Command::SaveDrafts(_)),
            "unexpected command while waiting for the registry: {command:?}"
        );
    }
}

fn shared_backing_registry(
    node: NodeId,
    workspace: WorkspaceId,
    sibling: WorkspaceId,
    backing_id: WorktreeId,
) -> RegistrySnapshot {
    let mut snapshot = fixtures::active_registry(node, workspace);
    let member = snapshot.workspaces.first_mut().unwrap();
    member.backing = WorkspaceBacking::Managed {
        worktree: backing_id,
    };
    let same_backing = WorkspaceDescriptor {
        id: sibling,
        ..member.clone()
    };
    snapshot.workspaces.push(same_backing);
    snapshot
}

#[gpui::test]
fn draft_destination_requires_the_active_exact_workspace_and_its_revision(cx: &mut TestAppContext) {
    language_tests::init(cx);
    let (link, mut commands) = Link::detached(8).unwrap();
    let (shell, cx) = cx.add_window_view(move |window, cx| {
        let mut shell = Shell::with_test_link(window, cx, link);
        assert!(shell.fixture_hide_sidebar_usage().is_some());
        shell
    });
    let node = NodeId::random();
    let workspace = WorkspaceId::random();
    let sibling = WorkspaceId::random();
    let draft = DraftId::random();
    let adjacent = DraftId::random();
    let backing_id = WorktreeId::random();
    let key = LayoutKey::Workspace { node, workspace };
    let mut snapshot = shared_backing_registry(node, workspace, sibling, backing_id);
    let connection = ConnectionEpochs::default()
        .admit(MachineKey::from_book("fixture"), node)
        .unwrap();
    let captured = shell.update_in(cx, |shell, window, cx| {
        let request = fixtures::bind_registry(shell, &mut commands, &connection, cx);
        let premature = chat(node, workspace, "early");
        assert_eq!(
            shell.seed_draft(draft, premature, &connection, window, cx),
            Err(SeedProblem::PlacementGone)
        );
        fixtures::answer_registry(shell, request, snapshot.clone(), cx);
        for (id, text) in [(draft, "keep"), (adjacent, "second draft")] {
            shell
                .seed_draft(id, chat(node, workspace, text), &connection, window, cx)
                .unwrap();
        }
        assert_eq!(
            shell
                .workspace_draft_context_scope(&key, draft)
                .unwrap()
                .root,
            WorkspaceRoot::Worktree {
                worktree: backing_id,
            }
        );
        assert_ne!(
            shell.workspace_draft_admission(&key, draft),
            shell.workspace_draft_admission(&key, adjacent)
        );
        let other = LayoutKey::Workspace {
            node,
            workspace: sibling,
        };
        assert!(shell.workspace_draft_admission(&other, draft).is_none());
        shell.workspace_draft_admission(&key, draft).unwrap()
    });
    cx.run_until_parked();
    cx.executor().advance_clock(Duration::from_secs(2));
    cx.run_until_parked();
    let update = next_registry(&mut commands);
    shell.update_in(cx, |shell, _window, cx| {
        snapshot.revision = snapshot.revision.next().unwrap();
        snapshot.workspaces.first_mut().unwrap().revision = snapshot.revision;
        fixtures::answer_registry(shell, update, snapshot.clone(), cx);
        let refreshed = shell.workspace_draft_admission(&key, draft).unwrap();
        assert_ne!(captured, refreshed);
        assert_eq!(captured.scope, refreshed.scope);
    });
    cx.run_until_parked();
    cx.executor().advance_clock(Duration::from_secs(2));
    cx.run_until_parked();
    let update = next_registry(&mut commands);
    shell.update_in(cx, |shell, window, cx| {
        snapshot.revision = snapshot.revision.next().unwrap();
        let member = snapshot.workspaces.first_mut().unwrap();
        member.lifecycle = WorkspaceLifecycle::Archived {
            at: member.created_at,
        };
        member.revision = snapshot.revision;
        fixtures::answer_registry(shell, update, snapshot, cx);
        assert!(shell.workspace_draft_context_scope(&key, draft).is_none());
        assert_eq!(
            shell.workspace_draft_field(&key, draft).unwrap().text(cx),
            "keep"
        );
        let archived = chat(node, workspace, "archived");
        assert_eq!(
            shell.seed_draft(DraftId::random(), archived, &connection, window, cx),
            Err(SeedProblem::PlacementGone)
        );
        shell
            .seed_draft(
                DraftId::random(),
                chat(node, sibling, "still active"),
                &connection,
                window,
                cx,
            )
            .unwrap();
        assert!(
            commands.try_recv().is_err(),
            "destination admission sends no prompt or start"
        );
    });
}

#[gpui::test]
fn draft_destination_does_not_follow_same_alias_to_a_new_admission(cx: &mut TestAppContext) {
    language_tests::init(cx);
    let (link, mut commands) = Link::detached(8).unwrap();
    let (shell, cx) = cx.add_window_view(move |window, cx| Shell::with_test_link(window, cx, link));
    let mut epochs = ConnectionEpochs::default();
    let node = NodeId::random();
    let alias = MachineKey::from_book("fixture");
    let original = epochs.admit(alias.clone(), node).unwrap();
    let reconnected = epochs.admit(alias.clone(), node).unwrap();
    let replaced = epochs.admit(alias, NodeId::random()).unwrap();
    let workspace = WorkspaceId::random();
    let key = LayoutKey::Workspace { node, workspace };
    let draft = DraftId::random();
    shell.update_in(cx, |shell, window, cx| {
        let request = fixtures::bind_registry(shell, &mut commands, &original, cx);
        let snapshot = fixtures::active_registry(node, workspace);
        fixtures::answer_registry(shell, request.clone(), snapshot.clone(), cx);
        shell
            .seed_draft(
                draft,
                chat(node, workspace, "original draft"),
                &original,
                window,
                cx,
            )
            .unwrap();
        assert!(shell.workspace_draft_admission(&key, draft).is_some());
        let target = DraftKey::Workspace {
            node,
            workspace,
            draft,
        };
        let retained = ContextAttachment::WorkspaceFile(WorkspaceFile {
            scope: shell.workspace_draft_context_scope(&key, draft).unwrap(),
            path: "synthetic.txt".parse().unwrap(),
            selection: Selection::Whole,
        });
        shell
            .areas
            .composer
            .contexts
            .tray(target)
            .reattach(retained.clone())
            .unwrap();

        let current = fixtures::bind_registry(shell, &mut commands, &reconnected, cx);
        fixtures::answer_registry(shell, request, snapshot.clone(), cx);
        assert_eq!(
            shell.seed_draft(
                DraftId::random(),
                chat(node, workspace, "stale"),
                &reconnected,
                window,
                cx
            ),
            Err(SeedProblem::PlacementGone)
        );
        fixtures::answer_registry(shell, current, snapshot.clone(), cx);
        assert!(shell.workspace_draft_admission(&key, draft).is_none());
        assert_eq!(
            shell.seed_draft(
                DraftId::random(),
                chat(node, workspace, "stale"),
                &original,
                window,
                cx
            ),
            Err(SeedProblem::DestinationChanged)
        );

        let current = fixtures::bind_registry(shell, &mut commands, &replaced, cx);
        fixtures::answer_registry(shell, current, snapshot, cx);
        let new_node = replaced.node();
        assert_eq!(
            shell.seed_draft(
                DraftId::random(),
                chat(new_node, workspace, "wrong node snapshot"),
                &replaced,
                window,
                cx
            ),
            Err(SeedProblem::PlacementGone)
        );
        assert_eq!(
            shell.workspace_draft_field(&key, draft).unwrap().text(cx),
            "original draft"
        );
        let tray = shell.areas.composer.contexts.get(target).unwrap();
        assert_eq!(
            tray.visible_intents().next().map(|(_, item)| item),
            Some(&retained)
        );
        assert!(
            commands.try_recv().is_err(),
            "destination refusal sends no prompt or start"
        );
    });
}
