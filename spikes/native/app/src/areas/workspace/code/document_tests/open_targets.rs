//! The rendered Files and header controls terminate at the recording launcher.

use std::path::Path;
use std::sync::Arc;

use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext, point, px};
use vessel_app_link::testing::{Reconnect, Scenario};
use vessel_app_view::open_targets::TargetId;
use vessel_proto::workspace::{DirEntry, DirListing, EntryKind, ListDir, RelPath, WorkspaceRoot};
use vessel_proto::{Call, ProjectId};

use crate::areas::workspace::{
    code::{Tab, actions, source_tests},
    open_targets::{Launched, Recording, Scratch, Shown, focus_primary, record_launches},
};
use crate::shell::Shell;

use super::{draft, finish_read, shown};

struct Desktop<'a> {
    shell: Entity<Shell>,
    cx: &'a mut VisualTestContext,
    scene: Scenario,
    project: ProjectId,
    launched: Arc<Recording>,
}

fn desktop<'a>(cx: &'a mut TestAppContext, cwd: &Path, bin: &Path) -> Desktop<'a> {
    let (shell, cx, mut scene) = source_tests::setup(cx);
    let (project, launched) = shell.update_in(cx, |shell, window, cx| {
        window.activate_window();
        let context = scene.context();
        let (session, project) = source_tests::prepare(shell, &context);
        source_tests::root(&mut scene, shell, session, project);
        source_tests::ready(&mut scene, shell);
        let info = source_tests::metadata(session, project);
        let mut card = vessel_app_view::Card::from_session(context.machine().as_str(), &info);
        card.detail.cwd = Some(cwd.display().to_string());
        card.detail.project = Some(project);
        shell.fleet.machines.first_mut().unwrap().sessions = vec![card];
        shell.add_flow_this_computer(vec![context.node()], cx);
        let panel = &mut shell.areas.workspace.code;
        panel.tab = Tab::Files;
        panel.target.as_mut().unwrap().cwd = Some(cwd.to_path_buf());
        shell.folder_read(
            &ListDir {
                root: WorkspaceRoot::Project { project },
                dir: RelPath::root(),
                ignored: true,
            },
            Ok(DirListing {
                entries: vec![DirEntry {
                    name: "src".to_owned(),
                    kind: EntryKind::Dir,
                    size: None,
                    ignored: false,
                }],
                more: false,
            }),
        );
        cx.notify();
        (project, record_launches(shell, bin))
    });
    Desktop {
        shell,
        cx,
        scene,
        project,
        launched,
    }
}

impl Desktop<'_> {
    fn open_line(&mut self, path: &RelPath, line: u32) -> Shown {
        self.shell.update_in(self.cx, |shell, window, cx| {
            shell.open_file_at(path.clone(), Some(line), cx);
            let call =
                source_tests::next_workspace_call(&mut self.scene, shell, "read the editor file");
            assert!(
                matches!(&call, Call::ReadFile(ask) if ask.path == *path
                    && ask.root == WorkspaceRoot::Project { project: self.project }),
                "{call:?}",
            );
            finish_read(shell, &mut self.scene, cx);
            shell.editor_frame(window, cx);
            assert!(shown(shell).goto.is_none());
            shell.shown_workspace().unwrap()
        })
    }

    fn click(&mut self, selector: &'static str) {
        self.cx.run_until_parked();
        let target = self.cx.debug_bounds(selector).unwrap();
        self.cx.simulate_click(target.center(), Modifiers::none());
        self.cx.run_until_parked();
    }

    fn close(&mut self) {
        self.shell.update(self.cx, |shell, _| {
            self.scene.close(shell.fixture_link()).unwrap();
        });
    }
}

#[gpui::test]
fn files_header_launches_the_retained_line_by_pointer_and_keyboard(cx: &mut TestAppContext) {
    let (bin, work) = (Scratch::new("line-bin"), Scratch::new("line-work"));
    let code = bin.file("code");
    let file = work.file("src/example.txt");
    let path = "src/example.txt".parse().unwrap();
    let mut test = desktop(cx, &work.0, &bin.0);
    let initial = test.open_line(&path, 1);
    assert_eq!(initial.file, Some((file.clone(), Some(1))));
    test.click("open-in-editor-primary");

    test.shell.update_in(test.cx, |shell, window, cx| {
        let instance = shown(shell).document.instance;
        draft(shell, "unsaved line\nnext line", window, cx);
        shell.open_file_at(path, Some(2), cx);
        shell.editor_frame(window, cx);
        assert!(shown(shell).goto.is_none());
        assert_eq!(shown(shell).document.instance, instance);
        let edit = shown(shell).edit.as_ref().unwrap();
        assert_eq!(
            edit.editor.as_ref().unwrap().text(cx),
            "unsaved line\nnext line"
        );
        focus_primary(shell, window, cx);
    });
    test.cx.run_until_parked();
    test.cx.simulate_keystrokes("enter");
    test.cx.run_until_parked();
    let expected = |line| {
        Launched::Start(
            code.clone(),
            vec![
                work.0.clone().into_os_string(),
                "--goto".into(),
                format!("{}:{line}", file.display()).into(),
            ],
        )
    };
    assert_eq!(test.launched.asked(), [expected(1), expected(2)]);
    test.shell.update(test.cx, |shell, _| {
        let calls = test.scene.transcript(shell.fixture_link()).unwrap();
        assert_eq!(
            calls
                .iter()
                .filter(|call| matches!(call, Call::ReadFile(_)))
                .count(),
            1
        );
        assert!(!calls.iter().any(|call| matches!(call, Call::WriteFile(_))));
    });
    test.close();
}

#[gpui::test]
fn old_header_actions_cannot_launch_after_tab_change_reopen_or_reconnect(cx: &mut TestAppContext) {
    let (bin, work) = (Scratch::new("stale-bin"), Scratch::new("stale-work"));
    let code = bin.file("code");
    let file = work.file("src/example.txt");
    let path = "src/example.txt".parse().unwrap();
    let mut test = desktop(cx, &work.0, &bin.0);
    let old = test.open_line(&path, 1);
    test.click("open-in-editor-caret");
    test.shell.update_in(test.cx, |shell, window, cx| {
        shell.code_tab(Tab::Changes, cx);
        let changes = source_tests::next_workspace_call(
            &mut test.scene,
            shell,
            "visit Changes before reopening Files",
        );
        assert!(
            matches!(&changes, Call::GitChanges(ask)
                if ask.root == WorkspaceRoot::Project { project: test.project }),
            "{changes:?}",
        );
        source_tests::ready(&mut test.scene, shell);
        shell.open_shown(&old, TargetId::VsCode, cx);
        assert!(shell.shown_workspace().unwrap().file.is_none());
        shell.code_tab(Tab::Files, cx);
        shell.file_back(shown(shell).document.instance, window, cx);
    });
    let reopened = test.open_line(&path, 1);
    assert_eq!(old.file, reopened.file);
    assert_ne!(old, reopened);
    test.shell.update(test.cx, |shell, cx| {
        shell.open_shown(&old, TargetId::VsCode, cx);
    });
    test.cx.run_until_parked();
    assert!(test.launched.asked().is_empty());
    test.click("open-in-editor-primary");
    let current = [Launched::Start(
        code,
        vec![
            work.0.clone().into_os_string(),
            "--goto".into(),
            format!("{}:1", file.display()).into(),
        ],
    )];
    assert_eq!(test.launched.asked(), current);

    test.shell.update(test.cx, |shell, cx| {
        let replacement = test
            .scene
            .reconnect(shell.fixture_link(), Reconnect::SameNode)
            .unwrap();
        shell.fleet.machines.first_mut().unwrap().connection_epoch = Some(replacement.epoch());
        shell.open_shown(&reopened, TargetId::VsCode, cx);
        assert!(shell.shown_workspace().unwrap().file.is_none());
    });
    test.cx.run_until_parked();
    assert_eq!(test.launched.asked(), current);
    test.close();
}

fn menu(test: &mut Desktop<'_>, path: &str, folder: bool, action: actions::Action) -> &'static str {
    test.shell.update_in(test.cx, |shell, window, cx| {
        shell.open_file_actions(
            path.parse().unwrap(),
            folder,
            false,
            point(px(400.0), px(170.0)),
            window,
            cx,
        );
        let target = shell
            .areas
            .workspace
            .code
            .files
            .actions
            .target
            .as_ref()
            .unwrap();
        let index = actions::items_for(target)
            .iter()
            .position(|item| *item == action)
            .unwrap();
        format!("menu-row-{index}").leak()
    })
}

#[gpui::test]
fn files_menu_launches_the_preferred_folder_and_reveals_only_the_current_entry(
    cx: &mut TestAppContext,
) {
    let (bin, work) = (Scratch::new("tree-bin"), Scratch::new("tree-work"));
    let _code = bin.file("code");
    let zed = bin.file("zed");
    let file = work.file("src/example.txt");
    let mut test = desktop(cx, &work.0, &bin.0);
    test.cx.run_until_parked();
    test.shell.update(test.cx, |shell, cx| {
        let workspace = shell.shown_workspace().unwrap();
        shell.choose_target(&workspace.machine, workspace.project, TargetId::Zed, cx);
    });
    let folder = menu(&mut test, "src", true, actions::Action::OpenInEditor);
    test.click(folder);
    let reveal = menu(&mut test, "src/example.txt", false, actions::Action::Reveal);
    test.click(reveal);
    let expected = [
        Launched::Start(zed, vec![work.0.join("src").into_os_string()]),
        Launched::Reveal(file),
    ];
    assert_eq!(test.launched.asked(), expected);

    let _stale = menu(&mut test, "src/example.txt", false, actions::Action::Reveal);
    test.shell.update_in(test.cx, |shell, window, cx| {
        shell.code_tab(Tab::Changes, cx);
        shell.file_action(actions::Action::Reveal, window, cx);
    });
    test.cx.run_until_parked();
    assert_eq!(test.launched.asked(), expected);
    test.close();
}
