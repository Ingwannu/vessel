//! An Explorer rename and its resulting branch reads over the framed Link.

use super::{Action, PathChange, RelPath, Shell};
use crate::areas::workspace::code::{Tab, source_tests};
use gpui::{Point, TestAppContext};
use vessel_app_kit::ui::{Context, Window};
use vessel_app_link::{Event, testing::Scenario, workspace::Answer};
use vessel_proto::workspace::{
    DirEntry, DirListing, EntryKind, ListDir, RenamePath, WorkspaceRoot,
};
use vessel_proto::{Ack, Call, ErrorCode, Outcome, Reply, WireError};

fn listing(entries: &[(&str, EntryKind)]) -> DirListing {
    DirListing {
        entries: entries
            .iter()
            .map(|(name, kind)| DirEntry {
                name: (*name).to_owned(),
                kind: *kind,
                size: None,
                ignored: false,
            })
            .collect(),
        more: false,
    }
}

fn deliver(scene: &mut Scenario, shell: &mut Shell, reply: Outcome, cx: &mut Context<'_, Shell>) {
    scene.reply(shell.fixture_link(), reply).unwrap();
    for _ in 0..32 {
        if let Event::Workspace { machine, answer } = scene.event(shell.fixture_link()).unwrap() {
            assert!(shell.workspace_answer(&machine, answer, cx));
            return;
        }
    }
    panic!("expected the original Explorer request's answer");
}

fn enter_rename(
    shell: &mut Shell,
    scene: &mut Scenario,
    request: &RenamePath,
    window: &mut Window,
    cx: &mut Context<'_, Shell>,
) {
    shell.open_file_actions(
        request.from.clone(),
        true,
        true,
        Point::default(),
        window,
        cx,
    );
    shell.file_action(Action::Rename, window, cx);
    let name = request.to.file_name().unwrap();
    shell.finish_edit(name, cx);
    // Pressing Enter again while the same mutation is pending is inert.
    shell.finish_edit(name, cx);
    let call = scene.request(shell.fixture_link()).unwrap();
    assert!(
        matches!(call, Call::RenamePath(ref got) if got == request),
        "{call:?}"
    );
}

fn names(shell: &Shell) -> Vec<&str> {
    shell
        .areas
        .workspace
        .code
        .files
        .rows
        .iter()
        .filter_map(|row| match row {
            super::TreeRow::Entry { path, .. } => Some(path.as_str()),
            super::TreeRow::Loading { .. }
            | super::TreeRow::Failed { .. }
            | super::TreeRow::More { .. }
            | super::TreeRow::Empty { .. } => None,
        })
        .collect()
}

fn seed_tree(shell: &mut Shell, root: WorkspaceRoot, cx: &mut Context<'_, Shell>) {
    for (dir, entries) in [
        (
            "",
            listing(&[("src", EntryKind::Dir), ("src-other", EntryKind::Dir)]),
        ),
        ("src", listing(&[("nested", EntryKind::Dir)])),
        ("src/nested", listing(&[("old.rs", EntryKind::File)])),
        ("src-other", listing(&[("other.rs", EntryKind::File)])),
    ] {
        let dir: RelPath = dir.parse().unwrap();
        shell.folder_read(
            &ListDir {
                root,
                dir: dir.clone(),
                ignored: true,
            },
            Ok(entries),
        );
        if !dir.is_root() {
            shell.toggle_folder(&dir, cx);
        }
    }
}

fn answer_branch_reads(
    scene: &mut Scenario,
    shell: &mut Shell,
    root: WorkspaceRoot,
    cx: &mut Context<'_, Shell>,
) {
    let mut dirs = Vec::new();
    for _ in 0..3 {
        let call = scene.request(shell.fixture_link()).unwrap();
        let Call::ListDir(ask) = call else {
            panic!("expected the renamed branch's listing, got {call:?}");
        };
        assert_eq!(ask.root, root);
        let entries = match ask.dir.as_str() {
            "" => listing(&[("code", EntryKind::Dir), ("src-other", EntryKind::Dir)]),
            "code" => listing(&[("nested", EntryKind::Dir)]),
            "code/nested" => listing(&[("fresh.rs", EntryKind::File)]),
            path => panic!("unexpected listing {path}"),
        };
        dirs.push(ask.dir);
        deliver(scene, shell, Outcome::Ok(Reply::ListDir(entries)), cx);
    }
    dirs.sort_unstable();
    assert_eq!(
        dirs.iter().map(RelPath::as_str).collect::<Vec<_>>(),
        ["", "code", "code/nested"]
    );
}

#[gpui::test]
fn files_rename_keeps_the_expanded_branch_and_relists_its_new_paths(cx: &mut TestAppContext) {
    let (shell, cx, mut scene) = source_tests::setup(cx);
    shell.update_in(cx, |shell, window, cx| {
        let (session, project) = source_tests::prepare(shell, &scene.context());
        source_tests::root(&mut scene, shell, session, project);
        source_tests::ready(&mut scene, shell);
        shell.areas.workspace.code.tab = Tab::Files;
        let root = WorkspaceRoot::Project { project };
        let request = RenamePath {
            root,
            from: "src".parse().unwrap(),
            to: "code".parse().unwrap(),
        };
        seed_tree(shell, root, cx);
        let original = [
            "src",
            "src/nested",
            "src/nested/old.rs",
            "src-other",
            "src-other/other.rs",
        ];
        assert_eq!(names(shell), original);

        enter_rename(shell, &mut scene, &request, window, cx);
        assert!(shell.workspace_answer(
            "other-host",
            Answer::PathChanged {
                change: PathChange::Rename(request.clone()),
                result: Ok(())
            },
            cx,
        ));
        assert_eq!(names(shell), original);
        deliver(
            &mut scene,
            shell,
            Outcome::Err(WireError::new(ErrorCode::Conflict, "destination exists")),
            cx,
        );
        assert_eq!(names(shell), original);
        assert!(shell.areas.workspace.code.files.actions.refused.is_some());

        enter_rename(shell, &mut scene, &request, window, cx);
        deliver(
            &mut scene,
            shell,
            Outcome::Ok(Reply::RenamePath(Ack {})),
            cx,
        );
        answer_branch_reads(&mut scene, shell, root, cx);
        assert_eq!(
            names(shell),
            [
                "code",
                "code/nested",
                "code/nested/fresh.rs",
                "src-other",
                "src-other/other.rs"
            ]
        );
        let files = &shell.areas.workspace.code.files;
        assert!(files.actions.refused.is_none());
        assert!(
            files
                .open
                .iter()
                .all(|path| !path.starts_with(&request.from))
        );
        assert!(
            files
                .listings
                .keys()
                .all(|path| !path.starts_with(&request.from))
        );
        let calls = scene.transcript(shell.fixture_link()).unwrap();
        assert_eq!(
            calls
                .iter()
                .filter(|call| matches!(call, Call::RenamePath(_)))
                .count(),
            2
        );
        scene.close(shell.fixture_link()).unwrap();
    });
}
