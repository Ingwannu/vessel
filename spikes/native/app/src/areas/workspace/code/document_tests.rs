//! GPUI's real editor and Files owner, with the workspace read framed by Link.

use std::time::Duration;

use super::{Tab, Viewer, source_tests};
use crate::shell::Shell;
use gpui::{AppContext as _, Entity, IntoElement, Render, TestAppContext, VisualTestContext};
use vessel_app_kit::ui::{Context, Window};
use vessel_app_link::{Event, testing::Scenario, workspace::Answer};
use vessel_app_view::{
    machine_book::Name,
    workspace::{
        editor::{AUTOSAVE_MS, EditorStatus},
        file_ticket::FileTicket,
        problem::Problem,
        save::{SaveFailure, Saved},
    },
};
use vessel_proto::{
    Call, Outcome, Reply,
    workspace::{ContentHash, FileContent, FileRead, FileVersion, RelPath, WriteExpect},
};

#[cfg(not(target_arch = "wasm32"))]
mod previews;
#[cfg(not(target_arch = "wasm32"))]
mod reconnect;

fn shown(shell: &Shell) -> &Viewer {
    shell.areas.workspace.code.files.viewer.as_ref().unwrap()
}

fn opened(shell: &mut Shell, scene: &mut Scenario, path: &RelPath, cx: &mut Context<'_, Shell>) {
    shell.open_file(path.clone(), cx);
    assert!(matches!(
        scene.request(shell.fixture_link()).unwrap(), Call::ReadFile(ask) if ask.path == *path
    ));
}

fn finish_read(shell: &mut Shell, scene: &mut Scenario, cx: &mut Context<'_, Shell>) {
    finish_text(shell, scene, "disk".to_owned(), cx);
}

fn finish_text(shell: &mut Shell, scene: &mut Scenario, text: String, cx: &mut Context<'_, Shell>) {
    let size = u64::try_from(text.len()).unwrap();
    scene
        .reply(
            shell.fixture_link(),
            Outcome::Ok(Reply::ReadFile(FileRead {
                version: FileVersion {
                    size,
                    modified: 0,
                    hash: Some(ContentHash::from_sha256([0xaa; 32])),
                },
                content: FileContent::Text { text, next: None },
            })),
        )
        .unwrap();
    for _ in 0..32 {
        if let Event::Workspace { machine, answer } = scene.event(shell.fixture_link()).unwrap()
            && matches!(&answer, Answer::Read { .. })
        {
            assert!(shell.workspace_answer(&machine, answer, cx));
            return;
        }
    }
    panic!("expected the original file's read event");
}

fn draft(shell: &mut Shell, text: &str, window: &mut Window, cx: &mut Context<'_, Shell>) {
    shell.editor_frame(window, cx);
    let editing = shown(shell).edit.as_ref().unwrap();
    let editor = editing.editor.as_ref().unwrap();
    // An accepted engine edit can reach the control before its owner event.
    editor.set_text(text, window, cx);
    assert_ne!(editing.model.content(), editor.text(cx));
}

#[gpui::test]
fn files_back_cancel_retains_live_draft_and_old_prompt_cannot_discard_a_reopened_file(
    cx: &mut TestAppContext,
) {
    let (shell, cx, mut scene) = source_tests::setup(cx);
    shell.update_in(cx, |shell, window, cx| {
        let (session, project) = source_tests::prepare(shell, &scene.context());
        source_tests::root(&mut scene, shell, session, project);
        source_tests::ready(&mut scene, shell);
        shell.areas.workspace.code.tab = Tab::Files;

        let path: RelPath = "a.rs".parse().unwrap();
        opened(shell, &mut scene, &path, cx);
        let instance = shown(shell).document.instance;
        let scope = shown(shell).document.scope.as_ref().unwrap();
        assert_eq!(scope.connection(), &scene.context());
        assert_eq!(
            scope.root(),
            vessel_proto::workspace::WorkspaceRoot::Project { project }
        );
        shell.file_back(instance, window, cx);
        assert_eq!(shown(shell).document.instance, instance);
        assert!(shown(shell).document.close.is_none());
        finish_read(shell, &mut scene, cx);

        draft(shell, "first draft", window, cx);
        let same_engine = shown(shell).edit.as_ref().unwrap().editor.clone().unwrap();
        let engine_revision = same_engine.revision(cx);
        shell.file_back(instance, window, cx);
        let canceled = shown(shell).document.close.as_ref().unwrap().key;
        shell.file_back_answered(canceled, false, window, cx);
        assert!(shown(shell).document.close.is_none());
        let editing = shown(shell).edit.as_ref().unwrap();
        assert_eq!(editing.model.content(), "first draft");
        assert_eq!(
            editing.editor.as_ref().unwrap().revision(cx),
            engine_revision
        );
        same_engine.set_text("same editor after Cancel", window, cx);
        assert_eq!(
            editing.editor.as_ref().unwrap().text(cx),
            "same editor after Cancel"
        );

        shell.open_file(path.clone(), cx);
        shell.open_file("different.rs".parse().unwrap(), cx);
        assert_eq!(shown(shell).document.instance, instance);
        assert_eq!(shown(shell).path, path);

        shell.file_back(instance, window, cx);
        let replacement_prompt = shown(shell).document.close.as_ref().unwrap().key;
        shell.file_back_answered(canceled, true, window, cx);
        assert!(shown(shell).document.close.is_some());
        shell.file_back_answered(replacement_prompt, true, window, cx);
        assert!(shell.areas.workspace.code.files.viewer.is_none());

        opened(shell, &mut scene, &path, cx);
        finish_read(shell, &mut scene, cx);
        draft(shell, "second draft", window, cx);
        let next: FileTicket = shown(shell).document.instance;
        assert_ne!(next, instance);
        shell.file_back(instance, window, cx);
        assert!(shown(shell).document.close.is_none());
        shell.file_back(next, window, cx);
        shell.file_back_answered(replacement_prompt, true, window, cx);
        let editing = shown(shell).edit.as_ref().unwrap();
        assert_eq!(editing.model.content(), "second draft");
        assert!(shown(shell).document.close.is_some());

        let calls = scene.transcript(shell.fixture_link()).unwrap();
        assert_eq!(
            calls
                .iter()
                .filter(|call| matches!(call, Call::ReadFile(_)))
                .count(),
            2
        );
        assert!(calls.iter().all(|call| !matches!(call, Call::WriteFile(_))));
        scene.close(shell.fixture_link()).unwrap();
    });
}

#[gpui::test]
fn files_back_refuses_to_discard_engine_text_newer_than_the_prompt(cx: &mut TestAppContext) {
    let (shell, cx, mut scene) = source_tests::setup(cx);
    shell.update_in(cx, |shell, window, cx| {
        let (session, project) = source_tests::prepare(shell, &scene.context());
        source_tests::root(&mut scene, shell, session, project);
        source_tests::ready(&mut scene, shell);
        shell.areas.workspace.code.tab = Tab::Files;
        opened(shell, &mut scene, &"a.rs".parse().unwrap(), cx);
        finish_read(shell, &mut scene, cx);
        draft(shell, "shown at prompt", window, cx);
        shell.file_back(shown(shell).document.instance, window, cx);
        let key = shown(shell).document.close.as_ref().unwrap().key;
        draft(shell, "accepted after prompt", window, cx);
        shell.file_back_answered(key, true, window, cx);
        let viewer = shown(shell);
        assert!(viewer.document.close.is_none());
        assert_eq!(
            viewer.edit.as_ref().unwrap().model.content(),
            "accepted after prompt"
        );
        scene.close(shell.fixture_link()).unwrap();
    });
}

// Rendering just the Files pane keeps other areas' framed requests out of
// this test while letting GPUI deliver the real editor's Change event.
struct FilesProbe(Entity<Shell>);

impl Render for FilesProbe {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        self.0.update(cx, |shell, cx| {
            super::files::render(shell, &vessel_app_kit::tokens(cx), window, cx)
        })
    }
}

fn save_fixture(cx: &mut TestAppContext) -> (Entity<Shell>, &mut VisualTestContext, Scenario) {
    crate::shell::language_tests::init(cx);
    let (link, scene) = Scenario::start(&Name::parse("fixture").unwrap()).unwrap();
    let (probe, cx) = cx.add_window_view(move |window, cx| {
        FilesProbe(cx.new(|cx| Shell::with_test_link(window, cx, link)))
    });
    (probe.read_with(cx, |probe, _| probe.0.clone()), cx, scene)
}

fn settle_lost_save(shell: &mut Shell, scene: &mut Scenario, cx: &mut Context<'_, Shell>) {
    scene.close_peer(shell.fixture_link()).unwrap();
    for _ in 0..32 {
        if let Event::Workspace { machine, answer } = scene.event(shell.fixture_link()).unwrap()
            && let Answer::Saved { .. } = &answer
        {
            assert!(matches!(
                &answer,
                Answer::Saved {
                    saved: Saved::Failed(SaveFailure::Call(Problem::Gone(_))),
                    ..
                }
            ));
            assert!(shell.workspace_answer(&machine, answer, cx));
            return;
        }
    }
    panic!("expected the original write's lost receipt");
}

#[gpui::test]
fn files_back_holds_the_same_draft_during_and_after_a_lost_save(cx: &mut TestAppContext) {
    let (shell, cx, mut scene) = save_fixture(cx);
    let path: RelPath = "pending.rs".parse().unwrap();
    let draft = "pending draft";
    let (instance, expected_root) = shell.update_in(cx, |shell, window, cx| {
        let (session, project) = source_tests::prepare(shell, &scene.context());
        source_tests::root(&mut scene, shell, session, project);
        source_tests::ready(&mut scene, shell);
        shell.areas.workspace.code.tab = Tab::Files;
        opened(shell, &mut scene, &path, cx);
        finish_read(shell, &mut scene, cx);
        shell.editor_frame(window, cx);

        let viewer = shown(shell);
        let editing = viewer.edit.as_ref().unwrap();
        let editor = editing.editor.as_ref().unwrap();
        assert_eq!(viewer.document.reads, 0);
        assert!(shell.active_editor_admitted());
        assert_eq!(editing.model.status(), EditorStatus::Clean);
        assert_eq!(editor.text(cx), "disk");
        window.activate_window();
        editor.focus(window, cx);
        (
            viewer.document.instance,
            viewer.document.scope.as_ref().unwrap().root(),
        )
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.run_until_parked();
    cx.simulate_keystrokes(if cfg!(target_os = "macos") {
        "cmd-a"
    } else {
        "ctrl-a"
    });
    cx.simulate_input(draft);
    cx.run_until_parked();
    shell.update_in(cx, |shell, _, cx| {
        let viewer = shown(shell);
        let editing = viewer.edit.as_ref().unwrap();
        assert_eq!(viewer.document.instance, instance);
        assert_eq!(editing.editor.as_ref().unwrap().text(cx), draft);
        assert_eq!(editing.model.content(), draft);
        assert_eq!(editing.model.status(), EditorStatus::Dirty);
        assert!(editing.model.writing().is_none());
    });

    // Poll the Change handler's timer before advancing virtual time. The
    // framed request below is the barrier before closing the peer.
    cx.executor()
        .advance_clock(Duration::from_millis(AUTOSAVE_MS));
    cx.run_until_parked();
    shell.update_in(cx, |shell, window, cx| {
        let editing = shown(shell).edit.as_ref().unwrap();
        assert_eq!(editing.model.status(), EditorStatus::Saving);
        assert!(editing.model.writing().is_some());
        let revision = editing.editor.as_ref().unwrap().revision(cx);
        let call = scene.request(shell.fixture_link()).unwrap();
        let Call::WriteFile(write) = call else {
            panic!("expected the guarded autosave, observed {call:?}");
        };
        assert_eq!(write.root, expected_root);
        assert_eq!(write.path, path);
        assert_eq!(write.text, draft);
        assert_eq!(
            write.expect,
            WriteExpect::Content {
                hash: ContentHash::from_sha256([0xaa; 32])
            }
        );

        shell.file_back(instance, window, cx);
        assert_eq!(shown(shell).document.instance, instance);
        assert!(shown(shell).document.close.is_none());

        settle_lost_save(shell, &mut scene, cx);
        let editing = shown(shell).edit.as_ref().unwrap();
        assert!(editing.model.writing().is_none());
        assert!(editing.save_unknown);
        shell.file_back(instance, window, cx);
        assert_eq!(shown(shell).document.instance, instance);
        assert!(shown(shell).document.close.is_none());
        let retained = shown(shell).edit.as_ref().unwrap().editor.as_ref().unwrap();
        assert_eq!(retained.revision(cx), revision);
        assert_eq!(retained.text(cx), draft);
        assert_eq!(
            scene
                .transcript(shell.fixture_link())
                .unwrap()
                .iter()
                .filter(|call| matches!(call, Call::WriteFile(_)))
                .count(),
            1
        );
        scene.close(shell.fixture_link()).unwrap();
    });
}

#[gpui::test]
fn file_browser_follows_arabic_reading_edges_and_retains_the_path_and_editor(
    cx: &mut TestAppContext,
) {
    use vessel_app_view::localization::{ENGLISH, Locale, Translator};

    let (shell, cx, mut scene) = save_fixture(cx);
    let path: RelPath = "src/literal-01.rs".parse().unwrap();
    let typed = "let value = \"مرحبا\";";
    let instance = shell.update_in(cx, |shell, window, cx| {
        let (session, project) = source_tests::prepare(shell, &scene.context());
        source_tests::root(&mut scene, shell, session, project);
        source_tests::ready(&mut scene, shell);
        shell.areas.workspace.code.tab = Tab::Files;
        shell.apply_language(Translator::get(ENGLISH).unwrap(), window, cx);
        opened(shell, &mut scene, &path, cx);
        finish_read(shell, &mut scene, cx);
        draft(shell, typed, window, cx);
        shown(shell).document.instance
    });
    let back_side = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| window.draw(cx).clear(cx));
        let back = cx.debug_bounds("code-file-back").unwrap();
        let path = cx.debug_bounds("code-file-path").unwrap();
        back.center().x > path.center().x
    };
    assert!(!back_side(cx));

    shell.update_in(cx, |shell, window, cx| {
        let arabic = Translator::get(Locale::from_tag("ar").unwrap()).unwrap();
        shell.apply_language(arabic, window, cx);
        let viewer = shown(shell);
        let editing = viewer.edit.as_ref().unwrap();
        assert_eq!(viewer.document.instance, instance);
        assert_eq!(viewer.path, path);
        assert_eq!(editing.editor.as_ref().unwrap().text(cx), typed);
    });
    assert!(back_side(cx));
    shell.update_in(cx, |shell, window, cx| {
        shell.apply_language(Translator::get(ENGLISH).unwrap(), window, cx);
        let calls = scene.transcript(shell.fixture_link()).unwrap();
        assert!(calls.iter().all(|call| !matches!(call, Call::WriteFile(_))));
        scene.close(shell.fixture_link()).unwrap();
    });
    assert!(!back_side(cx));
}
mod forge_fallback;
mod open_targets;
