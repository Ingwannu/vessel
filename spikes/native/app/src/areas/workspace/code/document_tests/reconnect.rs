//! Reconnect the actual retained editor through the fleet dispatcher and framed Link.

use gpui::TestAppContext;
use vessel_app_kit::ui::Context;
use vessel_app_link::Event;
use vessel_app_link::testing::{Reconnect, Scenario};
use vessel_app_link::workspace::code_source::{Answer as SourceAnswer, Request};
use vessel_app_view::connection::ConnectionContext;
use vessel_app_view::workspace::editor::ConflictKind;
use vessel_proto::workspace::panel_files::{
    FILE_PANELS_PROTOCOL, FileRevision, FileSize, ObservedFile,
};
use vessel_proto::workspace::{
    ContentHash, FileContent, FileRead, FileVersion, ReadFile, WorkspaceRoot,
};
use vessel_proto::{Call, Outcome, ProjectId, Reply, SessionId};

use super::{Shell, Tab, draft, finish_text, save_fixture, shown, source_tests};

fn reconnect(
    shell: &mut Shell,
    scene: &mut Scenario,
    change: Reconnect,
    cx: &mut Context<'_, Shell>,
) -> ConnectionContext {
    let context = scene.reconnect(shell.fixture_link(), change).unwrap();
    let mut fleet = shell.fleet.clone();
    fleet.machines[0].connection_epoch = Some(context.epoch());
    fleet.machines[0].node = Some(context.node());
    shell.receive_test_event(Event::Fleet(fleet), cx);
    context
}

fn verify_root(scene: &mut Scenario, shell: &Shell, session: SessionId, project: ProjectId) {
    assert!(matches!(scene.request(shell.fixture_link()).unwrap(),
        Call::GetSession(ask) if ask.session == session));
    scene
        .reply(
            shell.fixture_link(),
            Outcome::Ok(Reply::GetSession(source_tests::metadata(session, project))),
        )
        .unwrap();
}

fn snapshot(
    scene: &mut Scenario,
    shell: &Shell,
    expected: &ReadFile,
    text: &str,
    byte: u8,
) -> SourceAnswer {
    assert!(matches!(scene.request(shell.fixture_link()).unwrap(),
        Call::ObserveFile(ask) if ask.root == expected.root && ask.path == expected.path && ask.after.is_none()));
    let size = u64::try_from(text.len()).unwrap();
    let hash = ContentHash::from_sha256([byte; 32]);
    scene
        .reply(
            shell.fixture_link(),
            Outcome::Ok(Reply::ObserveFile(ObservedFile::Ready {
                revision: FileRevision {
                    size: FileSize(size),
                    hash: hash.clone(),
                },
            })),
        )
        .unwrap();
    assert_eq!(
        scene.request(shell.fixture_link()).unwrap(),
        Call::ReadFile(expected.clone())
    );
    scene
        .reply(
            shell.fixture_link(),
            Outcome::Ok(Reply::ReadFile(FileRead {
                version: FileVersion {
                    size,
                    modified: 0,
                    hash: Some(hash),
                },
                content: FileContent::Text {
                    text: text.to_owned(),
                    next: None,
                },
            })),
        )
        .unwrap();
    let result = source_tests::answer(scene, shell);
    assert!(
        matches!(result.request(), Request::FileWatch(watch) if watch.ask.path == expected.path)
    );
    assert!(result.is_current());
    result
}

#[gpui::test]
fn reconnecting_a_live_files_editor_refreshes_its_original_scope_and_keeps_the_draft(
    cx: &mut TestAppContext,
) {
    let (shell, cx, mut scene) = save_fixture(cx);
    shell.update_in(cx, |shell, window, cx| {
        let original = scene.context();
        let (session, project) = source_tests::prepare(shell, &original);
        shell.fleet.machines[0].protocol = FILE_PANELS_PROTOCOL;
        source_tests::root(&mut scene, shell, session, project);
        source_tests::ready(&mut scene, shell);
        shell.areas.workspace.code.tab = Tab::Files;
        let expected = super::super::editing::whole_read(WorkspaceRoot::Project { project }, "watch.md".parse().unwrap());
        shell.open_file(expected.path.clone(), cx);
        assert_eq!(scene.request(shell.fixture_link()).unwrap(), Call::ReadFile(expected.clone()));
        finish_text(shell, &mut scene, "old".to_owned(), cx);
        assert!(matches!(scene.request(shell.fixture_link()).unwrap(), Call::ObserveFile(ask) if ask.root == expected.root && ask.path == expected.path));
        let instance = shown(shell).document.instance;
        draft(shell, "unsaved in the live editor", window, cx);

        let first = reconnect(shell, &mut scene, Reconnect::SameNode, cx);
        verify_root(&mut scene, shell, session, project);
        let delayed = snapshot(&mut scene, shell, &expected, "stale disk response", 2);
        let current = reconnect(shell, &mut scene, Reconnect::SameNode, cx);
        assert_ne!(first, current);
        assert_eq!(current.node(), original.node());
        shell.receive_test_event(Event::CodeSource(Box::new(delayed)), cx);
        assert_eq!(shown(shell).edit.as_ref().unwrap().model.content(), "old");

        verify_root(&mut scene, shell, session, project);
        let fresh = snapshot(&mut scene, shell, &expected, "new disk version", 3);
        shell.receive_test_event(Event::CodeSource(Box::new(fresh)), cx);
        let viewer = shown(shell);
        assert_eq!(viewer.document.instance, instance);
        let editor = viewer.edit.as_ref().unwrap();
        assert_eq!(editor.model.content(), "unsaved in the live editor");
        assert_eq!(editor.editor.as_ref().unwrap().text(cx), "unsaved in the live editor");
        assert_eq!(editor.model.conflict(), Some((ConflictKind::Changed, true)));

        let _reconnected = reconnect(shell, &mut scene, Reconnect::SameNode, cx);
        verify_root(&mut scene, shell, session, ProjectId::random());
        let refused = source_tests::answer(&mut scene, shell);
        shell.receive_test_event(Event::CodeSource(Box::new(refused)), cx);
        assert!(matches!(scene.transcript(shell.fixture_link()).unwrap().as_slice(), [Call::GetSession(_)]));
        let different = reconnect(shell, &mut scene, Reconnect::DifferentNode, cx);
        assert_ne!(different.node(), original.node());
        assert!(scene.transcript(shell.fixture_link()).unwrap().is_empty());
        assert_eq!(shown(shell).edit.as_ref().unwrap().model.content(), "unsaved in the live editor");
        scene.close(shell.fixture_link()).unwrap();
    });
}
