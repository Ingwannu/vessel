//! Real isolated editors prove that a scoped draft never aliases global New.
use super::*;
use crate::{areas::labels::fixtures, shell::language_tests};
use gpui::TestAppContext;
use vessel_app_link::Link;
use vessel_app_view::composer::context::{ContextProblem, ContextText};
use vessel_app_view::connection::{ConnectionEpochs, MachineKey};
use vessel_app_view::machine_book::Name;
use vessel_proto::{NodeId, WorkspaceId};

mod admission;

fn connect(
    shell: &mut Shell,
    commands: &mut fixtures::Sent,
    node: NodeId,
    workspace: WorkspaceId,
    cx: &mut Context<'_, Shell>,
) -> (DraftDestination, ConnectionContext) {
    let connection = ConnectionEpochs::default()
        .admit(MachineKey::from_book("fixture"), node)
        .unwrap();
    let request = fixtures::bind_registry(shell, commands, &connection, cx);
    fixtures::answer_registry(
        shell,
        request,
        fixtures::active_registry(node, workspace),
        cx,
    );
    (
        DraftDestination {
            machine: Name::parse("fixture").unwrap(),
            node,
        },
        connection,
    )
}
fn seed(destination: DraftDestination, workspace: WorkspaceId, text: &str) -> DraftSeed {
    DraftSeed {
        destination,
        place: SeedPlace::ExistingWorkspace(workspace),
        launch: Launch::BlankTerminal,
        text: ContextText::parse(text).unwrap(),
        history: None,
    }
}
#[gpui::test]
fn exact_workspace_and_draft_are_required_and_busy_reseed_preserves_the_editor(
    cx: &mut TestAppContext,
) {
    language_tests::init(cx);
    let (link, mut commands) = Link::detached(8).unwrap();
    let (shell, cx) = cx.add_window_view(move |window, cx| Shell::with_test_link(window, cx, link));
    shell.update_in(cx, |shell, window, cx| {
        let node = NodeId::random();
        let workspace = WorkspaceId::random();
        let draft = DraftId::random();
        let (destination, connection) = connect(shell, &mut commands, node, workspace, cx);
        let key = LayoutKey::Workspace { node, workspace };
        shell
            .areas
            .draft
            .composer
            .set_text("global text", window, cx);
        shell
            .seed_draft(
                draft,
                seed(destination.clone(), workspace, "scoped text"),
                &connection,
                window,
                cx,
            )
            .unwrap();
        assert_eq!(
            shell.workspace_draft_field(&key, draft).unwrap().text(cx),
            "scoped text"
        );
        assert_eq!(shell.areas.draft.composer.text(cx), "global text");
        assert!(
            shell
                .workspace_draft_field(
                    &LayoutKey::Workspace {
                        node: NodeId::random(),
                        workspace
                    },
                    draft
                )
                .is_none()
        );
        assert!(
            shell
                .workspace_draft_field(
                    &LayoutKey::Workspace {
                        node,
                        workspace: WorkspaceId::random()
                    },
                    draft
                )
                .is_none()
        );
        assert!(
            shell
                .workspace_draft_field(&key, DraftId::random())
                .is_none()
        );
        assert!(shell.workspace_draft_context_scope(&key, draft).is_none());
        assert_eq!(
            shell.seed_draft(
                draft,
                seed(destination, workspace, "replacement"),
                &connection,
                window,
                cx
            ),
            Err(SeedProblem::Busy)
        );
        assert_eq!(
            shell.workspace_draft_field(&key, draft).unwrap().text(cx),
            "scoped text"
        );
        assert_eq!(
            shell.route,
            crate::routes::Route::Draft,
            "intake must precede opening the layout"
        );
    });
}
#[gpui::test]
fn bounded_intake_refuses_new_drafts_without_evicting_existing_content(cx: &mut TestAppContext) {
    language_tests::init(cx);
    let (link, mut commands) = Link::detached(8).unwrap();
    let (shell, cx) = cx.add_window_view(move |window, cx| Shell::with_test_link(window, cx, link));
    shell.update_in(cx, |shell, window, cx| {
        let node = NodeId::random();
        let workspace = WorkspaceId::random();
        let (destination, connection) = connect(shell, &mut commands, node, workspace, cx);
        let retained = DraftId::random();
        shell
            .seed_draft(
                retained,
                seed(destination.clone(), workspace, "retain"),
                &connection,
                window,
                cx,
            )
            .unwrap();
        for _ in 1..Drafts::MAX_DRAFTS {
            shell
                .seed_draft(
                    DraftId::random(),
                    seed(destination.clone(), workspace, ""),
                    &connection,
                    window,
                    cx,
                )
                .unwrap();
        }
        assert_eq!(
            shell.seed_draft(
                DraftId::random(),
                seed(destination, workspace, "overflow"),
                &connection,
                window,
                cx
            ),
            Err(SeedProblem::Context(ContextProblem::Capacity))
        );
        assert_eq!(
            shell
                .workspace_draft_field(&LayoutKey::Workspace { node, workspace }, retained)
                .unwrap()
                .text(cx),
            "retain"
        );
    });
}

#[gpui::test]
fn mode_comes_only_from_the_exact_drafts_retained_launch(cx: &mut TestAppContext) {
    language_tests::init(cx);
    let (link, mut commands) = Link::detached(8).unwrap();
    let (shell, cx) = cx.add_window_view(move |window, cx| Shell::with_test_link(window, cx, link));
    shell.update_in(cx, |shell, window, cx| {
        let node = NodeId::random();
        let workspace = WorkspaceId::random();
        let (destination, connection) = connect(shell, &mut commands, node, workspace, cx);
        let key = LayoutKey::Workspace { node, workspace };
        for (launch, expected) in [
            (Launch::Chat, Mode::Chat),
            (Launch::BlankTerminal, Mode::Terminal),
            (
                Launch::Profile(vessel_proto::terminal_profiles::Id::parse("configured").unwrap()),
                Mode::Terminal,
            ),
        ] {
            let draft = DraftId::random();
            let mut input = seed(destination.clone(), workspace, "");
            input.launch = launch;
            shell
                .seed_draft(draft, input, &connection, window, cx)
                .unwrap();
            assert_eq!(shell.workspace_draft_mode(&key, draft), Some(expected));
            assert_eq!(
                shell.workspace_draft_mode(
                    &LayoutKey::Workspace {
                        node: NodeId::random(),
                        workspace
                    },
                    draft
                ),
                None
            );
        }
        assert_eq!(shell.workspace_draft_mode(&key, DraftId::random()), None);
    });
}

#[gpui::test]
fn scoped_field_edits_keep_their_seed_and_never_overwrite_siblings(cx: &mut TestAppContext) {
    language_tests::init(cx);
    let (link, mut commands) = Link::detached(8).unwrap();
    let (shell, cx) = cx.add_window_view(move |window, cx| Shell::with_test_link(window, cx, link));
    let node = NodeId::random();
    let workspace = WorkspaceId::random();
    let first = DraftId::random();
    let sibling = DraftId::random();
    let key = LayoutKey::Workspace { node, workspace };
    let target = |draft| DraftKey::Workspace {
        node,
        workspace,
        draft,
    };
    shell.update_in(cx, |shell, window, cx| {
        let (destination, connection) = connect(shell, &mut commands, node, workspace, cx);
        shell.areas.draft.composer.set_text("global", window, cx);
        shell.new_chat_kept(cx);
        for (draft, text) in [(first, "first"), (sibling, "sibling")] {
            shell
                .seed_draft(
                    draft,
                    seed(destination.clone(), workspace, text),
                    &connection,
                    window,
                    cx,
                )
                .unwrap();
            assert_eq!(shell.areas.composer.drafts.text(target(draft)), text);
        }
        shell
            .workspace_draft_field(&key, first)
            .unwrap()
            .replace_all("edited", window, cx);
    });
    cx.run_until_parked();
    shell.update_in(cx, |shell, _, cx| {
        assert_eq!(shell.areas.composer.drafts.text(target(first)), "edited");
        assert_eq!(shell.areas.composer.drafts.text(target(sibling)), "sibling");
        assert_eq!(shell.areas.composer.drafts.text(DraftKey::New), "global");
        assert_eq!(shell.areas.draft.composer.text(cx), "global");
    });
}
