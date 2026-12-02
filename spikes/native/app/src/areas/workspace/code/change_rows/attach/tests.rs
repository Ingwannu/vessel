//! Exercise the rendered Changes action and a callback retained across refresh.

use super::super::super::source_tests::{prepare, ready, root, setup, summary};
use super::{ContextAttachment, DraftKey, Intent, Selection, Shell, attachment_scope};
use gpui::TestAppContext;
use vessel_app_kit::ui::{Context, Window};
use vessel_app_link::testing::Scenario;
use vessel_app_view::connection::{ConnectionEpochs, MachineKey};
use vessel_app_view::layout::{HostAlias, LayoutKey, OpenIntent, Placement, Target};
use vessel_app_view::machine_book::Name;
use vessel_app_view::workspace::file_scope::FileScope;
use vessel_proto::{Call, NodeId, ProjectId, SessionId, workspace::WorkspaceRoot};

fn prepare_header(
    shell: &mut Shell,
    scene: &mut Scenario,
    window: &mut Window,
    cx: &mut Context<'_, Shell>,
) -> (SessionId, ProjectId) {
    let (session, project) = prepare(shell, &scene.context());
    let workspace = LayoutKey::Session {
        machine: HostAlias::parse(scene.context().machine().as_str()).unwrap(),
        session,
    };
    let _tab = shell
        .layout_open_target(
            &workspace,
            Target::Agent(session),
            OpenIntent::Reveal,
            Placement::Focused,
            window,
            cx,
        )
        .unwrap();
    let _closed = shell
        .areas
        .workspace
        .code
        .changes
        .closed
        .insert("a.rs".parse().unwrap());
    root(scene, shell, session, project);
    ready(scene, shell);
    (session, project)
}

#[gpui::test]
fn changes_header_add_to_chat_attaches_a_path_without_submitting(cx: &mut TestAppContext) {
    let (shell, cx, mut scene) = setup(cx);
    cx.simulate_resize(gpui::size(gpui::px(1280.0), gpui::px(800.0)));
    let (session, project) = shell.update_in(cx, |shell, window, cx| {
        let place = prepare_header(shell, &mut scene, window, cx);
        shell
            .areas
            .session
            .composer
            .set_text("keep this", window, cx);
        place
    });
    cx.run_until_parked();
    let before = shell.update(cx, |shell, _| {
        scene.transcript(shell.fixture_link()).unwrap()
    });
    let add = cx.debug_bounds("changes-add-to-chat-0").unwrap();
    cx.simulate_click(add.center(), gpui::Modifiers::none());
    cx.run_until_parked();
    shell.update_in(cx, |shell, window, cx| {
        let target = DraftKey::Session { session };
        let tray = shell.areas.composer.contexts.get(target).unwrap();
        let attachments = tray.visible().collect::<Vec<_>>();
        let [ContextAttachment::WorkspaceFile(file)] = attachments.as_slice() else {
            panic!("expected one workspace path");
        };
        assert_eq!(file.path.as_str(), "a.rs");
        assert_eq!(file.scope.root, WorkspaceRoot::Project { project });
        let expected_machine = Name::parse(scene.context().machine().as_str()).unwrap();
        assert_eq!(file.scope.machine, expected_machine);
        assert_eq!(file.selection, Selection::Whole);
        let editor = &shell.areas.session.composer;
        assert_eq!(editor.text(cx), "keep this");
        assert!(editor.focus_handle(cx).is_focused(window));
        assert!(
            shell
                .areas
                .workspace
                .code
                .changes
                .closed
                .contains(&file.path)
        );
        assert_eq!(scene.transcript(shell.fixture_link()).unwrap(), before);
        scene.close(shell.fixture_link()).unwrap();
    });
}

#[gpui::test]
fn changes_header_add_to_chat_ignores_a_refreshed_comparison(cx: &mut TestAppContext) {
    let (shell, cx, mut scene) = setup(cx);
    shell.update_in(cx, |shell, window, cx| {
        let (session, _) = prepare_header(shell, &mut scene, window, cx);
        let changes = summary();
        let change = &changes.files[0];
        let old = Intent::capture(shell, change, cx).unwrap();
        shell.reread_changes();
        assert!(matches!(
            scene.request(shell.fixture_link()).unwrap(),
            Call::GitChanges(_)
        ));
        ready(&mut scene, shell);
        assert!(Intent::capture(shell, change, cx).is_some());
        old.apply(shell, window, cx);
        assert!(!shell.composer_has_context(DraftKey::Session { session }));
        scene.close(shell.fixture_link()).unwrap();
    });
}

#[test]
fn changes_header_add_to_chat_rejects_an_invalid_machine_book_name() {
    let connection = ConnectionEpochs::default()
        .admit(MachineKey::from_book("invalid/name"), NodeId::random())
        .unwrap();
    let root = WorkspaceRoot::Project {
        project: ProjectId::random(),
    };
    assert!(attachment_scope(&FileScope::new(connection, root)).is_none());
}
