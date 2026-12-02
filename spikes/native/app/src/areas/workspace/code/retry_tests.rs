//! A failed Source read and its Retry run through the normal framed owner.
use super::source_tests::{prepare, ready, root, setup};
use super::*;
use gpui::TestAppContext;
use vessel_app_link::{Event, testing::Scenario, workspace::Answer};
use vessel_app_view::workspace::editor::EditorStatus;
use vessel_proto::{
    Call, ErrorCode, Outcome, Reply, WireError,
    workspace::{
        ContentHash, FileContent, FileRead, FileVersion, ReadFile,
        panel_files::{FILE_PANELS_PROTOCOL, FileRevision, FileSize, ObservedFile},
    },
};

fn receive_file_answer(
    scene: &mut Scenario,
    shell: &mut Shell,
    outcome: Outcome,
    accepts: fn(&Answer) -> bool,
    cx: &mut Context<'_, Shell>,
) {
    scene.reply(shell.fixture_link(), outcome).unwrap();
    for _ in 0..32 {
        if let Event::Workspace { machine, answer } = scene.event(shell.fixture_link()).unwrap()
            && accepts(&answer)
        {
            assert!(shell.workspace_answer(&machine, answer, cx));
            return;
        }
    }
    panic!("expected the file's workspace answer");
}

fn receive_read(
    scene: &mut Scenario,
    shell: &mut Shell,
    outcome: Outcome,
    cx: &mut Context<'_, Shell>,
) {
    receive_file_answer(
        scene,
        shell,
        outcome,
        |answer| matches!(answer, Answer::Read { .. }),
        cx,
    );
}

fn failed_read(scene: &mut Scenario, shell: &mut Shell, cx: &mut Context<'_, Shell>) -> ReadFile {
    let Call::ReadFile(ask) = scene.request(shell.fixture_link()).unwrap() else {
        panic!("expected file.read");
    };
    receive_read(
        scene,
        shell,
        Outcome::Err(WireError::new(
            ErrorCode::NotFound,
            "fixture file is missing",
        )),
        cx,
    );
    assert_eq!(editor(shell).model.status(), EditorStatus::Failed);
    ask
}

fn viewer(shell: &Shell) -> &Viewer {
    shell.areas.workspace.code.files.viewer.as_ref().unwrap()
}

fn editor(shell: &Shell) -> &editing::Editing {
    viewer(shell).edit.as_ref().unwrap()
}

#[gpui::test]
fn a_failed_source_read_retries_the_same_workspace_file(cx: &mut TestAppContext) {
    let (shell, cx, mut scene) = setup(cx);
    shell.update_in(cx, |shell, window, cx| {
        let (session, project) = prepare(shell, &scene.context());
        root(&mut scene, shell, session, project);
        ready(&mut scene, shell);
        shell.areas.workspace.code.tab = Tab::Files;
        let path: RelPath = "returning.rs".parse().unwrap();
        shell.open_file(path.clone(), cx);
        let read = failed_read(&mut scene, shell, cx);
        assert_eq!(read.path, path);
        assert_eq!(read.root, WorkspaceRoot::Project { project });
        let earlier = editor(shell).opening.clone();

        // A settled close lets the same path open with a separate Retry.
        let instance = viewer(shell).document.instance;
        shell.file_back(instance, window, cx);
        assert!(shell.areas.workspace.code.files.viewer.is_none());
        shell.open_file(path, cx);
        assert_eq!(failed_read(&mut scene, shell, cx), read);
        shell.editor_retry(&earlier, cx);
        assert_eq!(editor(shell).model.status(), EditorStatus::Failed);
        let current = editor(shell).opening.clone();
        shell.editor_retry(&current, cx);
        assert_eq!(editor(shell).model.status(), EditorStatus::Loading);
        shell.editor_retry(&current, cx);
        assert!(matches!(scene.request(shell.fixture_link()).unwrap(), Call::ReadFile(again) if again == read));
        receive_read(
            &mut scene, shell,
            Outcome::Ok(Reply::ReadFile(FileRead {
                version: FileVersion { size: 4, modified: 0, hash: None },
                content: FileContent::Text { text: "back".to_owned(), next: None },
            })),
            cx,
        );
        assert_eq!(editor(shell).model.content(), "back");
        assert_eq!(editor(shell).model.status(), EditorStatus::Clean);
        scene.close(shell.fixture_link()).unwrap();
    });
}

#[gpui::test]
fn an_open_missing_source_follows_the_file_when_it_returns(cx: &mut TestAppContext) {
    let (shell, cx, mut scene) = setup(cx);
    shell.update_in(cx, |shell, _, cx| {
        let (session, project) = prepare(shell, &scene.context());
        for machine in &mut shell.fleet.machines {
            machine.protocol = FILE_PANELS_PROTOCOL;
        }
        root(&mut scene, shell, session, project);
        ready(&mut scene, shell);
        shell.areas.workspace.code.tab = Tab::Files;
        shell.open_file("returning.rs".parse().unwrap(), cx);
        let tried = failed_read(&mut scene, shell, cx);
        assert!(matches!(
            scene.request(shell.fixture_link()).unwrap(),
            Call::ObserveFile(ask)
                if ask.after == Some(ObservedFile::Missing)
                    && ask.path == tried.path && ask.root == tried.root
        ));

        let hash = ContentHash::from_sha256([1; 32]);
        receive_file_answer(
            &mut scene, shell,
            Outcome::Ok(Reply::ObserveFile(ObservedFile::Ready {
                revision: FileRevision { size: FileSize(4), hash: hash.clone() },
            })),
            |answer| matches!(answer, Answer::Observed { .. }),
            cx,
        );
        assert_eq!(editor(shell).model.status(), EditorStatus::Loading);
        assert!(matches!(scene.request(shell.fixture_link()).unwrap(), Call::ReadFile(ask) if ask == tried));
        receive_read(
            &mut scene, shell,
            Outcome::Ok(Reply::ReadFile(FileRead {
                version: FileVersion { size: 4, modified: 0, hash: Some(hash) },
                content: FileContent::Text { text: "back".to_owned(), next: None },
            })),
            cx,
        );
        assert_eq!(editor(shell).model.content(), "back");
        assert_eq!(editor(shell).model.status(), EditorStatus::Clean);
        scene.close(shell.fixture_link()).unwrap();
    });
}

fn deleted_draft(
    scene: &mut Scenario,
    shell: &mut Shell,
    path: &RelPath,
    draft: &str,
    window: &mut Window,
    cx: &mut Context<'_, Shell>,
) -> editing::Opening {
    shell.open_file(path.clone(), cx);
    assert!(
        matches!(scene.request(shell.fixture_link()).unwrap(), Call::ReadFile(ask) if ask.path == *path)
    );
    receive_read(
        scene,
        shell,
        Outcome::Ok(Reply::ReadFile(FileRead {
            version: FileVersion {
                size: 4,
                modified: 0,
                hash: None,
            },
            content: FileContent::Text {
                text: "disk".to_owned(),
                next: None,
            },
        })),
        cx,
    );
    shell.editor_frame(window, cx);
    let control = editor(shell).editor.clone().unwrap();
    control.set_text(draft, window, cx);
    shell.editor_changed(cx);
    shell.reread_shown_file();
    assert!(
        matches!(scene.request(shell.fixture_link()).unwrap(), Call::ReadFile(ask) if ask.path == *path)
    );
    receive_read(
        scene,
        shell,
        Outcome::Err(WireError::new(
            ErrorCode::NotFound,
            "fixture file was removed",
        )),
        cx,
    );
    assert!(editor(shell).can_copy_deleted_draft());
    editor(shell).opening.clone()
}

#[gpui::test]
fn copying_a_deleted_source_draft_uses_live_text_and_refuses_an_old_opening(
    cx: &mut TestAppContext,
) {
    let (shell, cx, mut scene) = setup(cx);
    shell.update_in(cx, |shell, window, cx| {
        let (session, project) = prepare(shell, &scene.context());
        root(&mut scene, shell, session, project);
        ready(&mut scene, shell);
        shell.areas.workspace.code.tab = Tab::Files;
        let path = "draft.txt".parse().unwrap();
        let first = deleted_draft(
            &mut scene,
            shell,
            &path,
            "draft before more typing",
            window,
            cx,
        );
        let control = editor(shell).editor.clone().unwrap();
        control.set_text("latest draft\n새 줄\n", window, cx);
        assert_eq!(editor(shell).model.content(), "draft before more typing");
        shell.copy_deleted_draft(&first, cx);
        assert_eq!(
            cx.read_from_clipboard()
                .and_then(|item| item.text())
                .as_deref(),
            Some("latest draft\n새 줄\n")
        );
        assert!(editor(shell).can_copy_deleted_draft());
        assert_eq!(control.text(cx), "latest draft\n새 줄\n");

        let instance = viewer(shell).document.instance;
        shell.file_back(instance, window, cx);
        let key = viewer(shell).document.close.as_ref().unwrap().key;
        shell.file_back_answered(key, false, window, cx);
        assert!(editor(shell).can_copy_deleted_draft());
        assert_eq!(control.text(cx), "latest draft\n새 줄\n");

        shell.file_back(instance, window, cx);
        let key = viewer(shell).document.close.as_ref().unwrap().key;
        shell.file_back_answered(key, true, window, cx);
        assert!(shell.areas.workspace.code.files.viewer.is_none());

        let reopened = deleted_draft(&mut scene, shell, &path, "a different draft", window, cx);
        shell.copy_deleted_draft(&first, cx);
        assert_eq!(
            cx.read_from_clipboard()
                .and_then(|item| item.text())
                .as_deref(),
            Some("latest draft\n새 줄\n")
        );
        shell.copy_deleted_draft(&reopened, cx);
        assert_eq!(
            cx.read_from_clipboard()
                .and_then(|item| item.text())
                .as_deref(),
            Some("a different draft")
        );
        assert!(editor(shell).can_copy_deleted_draft());
        assert!(
            scene
                .transcript(shell.fixture_link())
                .unwrap()
                .iter()
                .all(|call| !matches!(call, Call::WriteFile(_)))
        );
        scene.close(shell.fixture_link()).unwrap();
    });
}
