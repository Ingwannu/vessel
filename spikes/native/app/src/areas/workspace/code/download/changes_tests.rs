//! A save dialog opened from Changes retains the checkout that supplied its row.

use gpui::TestAppContext;
use vessel_proto::{
    Call, ErrorCode, Outcome, Reply, WireError,
    workspace::{
        ChangeStatus, WorkspaceRoot,
        panel_files::{FILE_PANELS_PROTOCOL, FileOffset},
    },
};

use super::*;
use crate::areas::workspace::code::{
    change_path::Target,
    source_tests::{answer, prepare, root, setup, summary},
};

#[gpui::test]
fn changes_download_uses_renamed_destination_and_refuses_stale_save_dialog(
    cx: &mut TestAppContext,
) {
    let (shell, cx, mut scene) = setup(cx);
    shell.update_in(cx, |shell, _, cx| {
        let (session, project) = prepare(shell, &scene.context());
        root(&mut scene, shell, session, project);
        let mut changes = summary();
        let renamed: RelPath = "docs/new-name.txt".parse().unwrap();
        let entry = changes.files.first_mut().unwrap();
        entry.path = renamed.clone();
        entry.old_path = Some("docs/old-name.txt".parse().unwrap());
        entry.status = ChangeStatus::Renamed;
        let mut deleted = entry.clone();
        deleted.path = "docs/deleted.txt".parse().unwrap();
        deleted.old_path = None;
        deleted.status = ChangeStatus::Deleted;
        let deleted_path = deleted.path.clone();
        changes.files.push(deleted);
        scene
            .reply(
                shell.fixture_link(),
                Outcome::Ok(Reply::GitChanges(changes.clone())),
            )
            .unwrap();
        shell.workspace_source_answer(answer(&mut scene, shell), cx);

        let target = Target::capture(shell, &renamed).unwrap();
        assert!(target.download_source(shell).is_none());
        shell.fleet.machines.first_mut().unwrap().protocol = FILE_PANELS_PROTOCOL;
        assert!(
            Target::capture(shell, &deleted_path)
                .unwrap()
                .download_source(shell)
                .is_none()
        );
        let chosen_earlier = target.download_source(shell).unwrap();

        // Keep the same node connection and file name while switching projects.
        let (next_session, next_project) = prepare(shell, &scene.context());
        root(&mut scene, shell, next_session, next_project);
        shell.fleet.machines.first_mut().unwrap().protocol = FILE_PANELS_PROTOCOL;
        scene
            .reply(
                shell.fixture_link(),
                Outcome::Ok(Reply::GitChanges(changes)),
            )
            .unwrap();
        shell.workspace_source_answer(answer(&mut scene, shell), cx);
        assert!(target.download_source(shell).is_none());
        let destination = std::env::temp_dir().join(format!("changes-download-{next_project}.txt"));
        shell.download_picked(chosen_earlier, renamed.clone(), destination.clone(), cx);
        assert!(shell.areas.workspace.latest_download.is_none());

        let source = Target::capture(shell, &renamed)
            .unwrap()
            .download_source(shell)
            .unwrap();
        shell.download_picked(source, renamed.clone(), destination.clone(), cx);
        assert!(shell.areas.workspace.latest_download.is_some());
        let request = scene.request(shell.fixture_link()).unwrap();
        let Call::ReadFileBytes(ask) = request else {
            panic!("expected the selected checkout file read, got {request:?}");
        };
        assert_eq!(
            ask.root,
            WorkspaceRoot::Project {
                project: next_project
            }
        );
        assert_eq!(ask.path, renamed);
        assert_eq!(ask.offset, FileOffset::ZERO);
        assert!(ask.expected.is_none());
        // The Link fixture separately tests publication. Here the synthetic
        // refusal covers the selection and routing without writing a file.
        scene
            .reply(
                shell.fixture_link(),
                Outcome::Err(WireError::new(ErrorCode::NotFound, "synthetic file")),
            )
            .unwrap();
        assert!(!destination.exists());
        scene.close(shell.fixture_link()).unwrap();
    });
}
