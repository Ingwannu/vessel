//! The Changes clipboard action uses the framed summary of the visible checkout.

use gpui::TestAppContext;
use vessel_proto::{Outcome, Reply, workspace::ChangeStatus};

use super::*;
use crate::areas::workspace::code::source_tests::{answer, prepare, root, setup, summary};

#[gpui::test]
fn changes_copies_the_shown_relative_path_and_refuses_a_stale_checkout(cx: &mut TestAppContext) {
    let (shell, cx, mut scene) = setup(cx);
    shell.update_in(cx, |shell, window, cx| {
        let (session, project) = prepare(shell, &scene.context());
        root(&mut scene, shell, session, project);
        let mut changes = summary();
        let path: RelPath = "src/renamed file.rs".parse().unwrap();
        let file = changes.files.first_mut().expect("one synthetic change");
        file.path = path.clone();
        file.old_path = Some("src/old.rs".parse().unwrap());
        file.status = ChangeStatus::Renamed;
        scene
            .reply(
                shell.fixture_link(),
                Outcome::Ok(Reply::GitChanges(changes.clone())),
            )
            .unwrap();
        shell.workspace_source_answer(answer(&mut scene, shell), cx);

        let target = Target::capture(shell, &path).expect("the admitted working change");
        let at = gpui::point(gpui::px(24.0), gpui::px(24.0));
        shell.open_changed_path_menu(target.clone(), at, window, cx);
        assert!(shell.areas.workspace.code.changes.path_menu.menu.is_open());
        shell.copy_changed_relative_path(&target, cx);
        assert_eq!(
            cx.read_from_clipboard()
                .and_then(|item| item.text())
                .as_deref(),
            Some("src/renamed file.rs")
        );

        // Even an identical path in another checkout cannot justify an old choice.
        cx.write_to_clipboard(ClipboardItem::new_string("sentinel".to_owned()));
        let (next_session, next_project) = prepare(shell, &scene.context());
        root(&mut scene, shell, next_session, next_project);
        scene
            .reply(
                shell.fixture_link(),
                Outcome::Ok(Reply::GitChanges(changes)),
            )
            .unwrap();
        shell.workspace_source_answer(answer(&mut scene, shell), cx);
        assert!(Target::capture(shell, &path).is_some());
        assert!(!shell.areas.workspace.code.changes.path_menu.menu.is_open());
        shell.open_changed_path_menu(target.clone(), at, window, cx);
        assert!(!shell.areas.workspace.code.changes.path_menu.menu.is_open());
        shell.copy_changed_relative_path(&target, cx);
        assert_eq!(
            cx.read_from_clipboard()
                .and_then(|item| item.text())
                .as_deref(),
            Some("sentinel")
        );
        scene.close(shell.fixture_link()).unwrap();
    });
}
