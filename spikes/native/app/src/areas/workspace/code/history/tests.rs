//! The guarded native comparison owns historical file diffs through the actual Link.

use gpui::TestAppContext;
use vessel_app_view::workspace::{
    changes::FileState,
    diff_rows::{DiffBody, DiffRow},
};
use vessel_proto::{
    Call, Outcome, Reply,
    workspace::{
        ChangeStatus, CommitInfo, DiffContent, DiffLine, FileDiff, Hunk, LineKind, RelPath,
    },
};

use super::*;
use crate::areas::workspace::code::source_tests::{answer, prepare, ready, root, setup, summary};

fn commit(id: CommitId, subject: &str) -> CommitInfo {
    CommitInfo {
        id,
        parents: Vec::new(),
        author: "Fixture".to_owned(),
        time: chrono::DateTime::UNIX_EPOCH,
        subject: subject.to_owned(),
    }
}

fn diff(path: RelPath, added: &str) -> Outcome {
    Outcome::Ok(Reply::GitDiff(FileDiff {
        path,
        old_path: None,
        status: ChangeStatus::Modified,
        mode: None,
        content: DiffContent::Hunks {
            hunks: vec![Hunk {
                old_start: 1,
                old_lines: 1,
                new_start: 1,
                new_lines: 1,
                section: None,
                lines: vec![
                    DiffLine {
                        kind: LineKind::Removed,
                        text: "parent".to_owned(),
                        cut: false,
                    },
                    DiffLine {
                        kind: LineKind::Added,
                        text: added.to_owned(),
                        cut: false,
                    },
                ],
            }],
        },
        more_from: None,
    }))
}

#[gpui::test]
fn changes_displays_the_selected_historical_commit_file_diff(cx: &mut TestAppContext) {
    let (shell, cx, mut scene) = setup(cx);
    shell.update_in(cx, |shell, window, cx| {
        let (session, project) = prepare(shell, &scene.context());
        let checkout = WorkspaceRoot::Project { project };
        root(&mut scene, shell, session, project);
        ready(&mut scene, shell);
        shell.toggle_comparison_picker(window, cx);
        assert!(matches!(scene.request(shell.fixture_link()).unwrap(),
            Call::GitLog(ask) if ask == (ReadLog {
                root: checkout, from: None, skip: 0, limit: Some(20)
            })
        ));
        let older_id = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
            .parse()
            .expect("valid older commit fixture ID");
        let mut old = commit(older_id, "Older commit");
        let parent = "cccccccccccccccccccccccccccccccccccccccc".parse().unwrap();
        old.parents.push(parent);
        let newest_id = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
            .parse()
            .expect("valid newest commit fixture ID");
        let mut head = commit(newest_id, "Newest commit");
        head.parents.push(old.id.clone());
        let scope = DiffScope::Commit { id: old.id.clone() };
        scene
            .reply(
                shell.fixture_link(),
                Outcome::Ok(Reply::GitLog(CommitPage {
                    commits: vec![head.clone(), old.clone()],
                    more: false,
                })),
            )
            .unwrap();
        let history = answer(&mut scene, shell);
        assert!(history.is_current());
        shell.workspace_source_answer(history, cx);
        let mut rows = Vec::new();
        let (request, ids) = append_history_rows(shell, &mut rows).unwrap();
        assert_eq!(
            rows.get(1).map(|row| row.label.as_ref()),
            Some("Older commit")
        );
        assert_eq!(ids, [head.id.clone(), old.id.clone()]);
        shell.choose_history_commit(&request, &ids[1], cx);
        assert!(shell.review_key().is_none());
        assert!(matches!(scene.request(shell.fixture_link()).unwrap(),
            Call::GitChanges(ask) if ask.root == checkout && ask.scope == scope
        ));
        let mut historical_summary = summary();
        historical_summary.from = old.parents.first().cloned();
        scene
            .reply(
                shell.fixture_link(),
                Outcome::Ok(Reply::GitChanges(historical_summary)),
            )
            .unwrap();
        shell.code_source_answer(answer(&mut scene, shell));
        assert_eq!(shell.shown_changes_context().unwrap().comparison(), &scope);
        let path = "a.rs".parse().unwrap();
        shell.read_diff(&path, None);
        assert!(matches!(scene.request(shell.fixture_link()).unwrap(),
            Call::GitDiff(ask) if ask.root == checkout && ask.scope == scope && ask.path == path
        ));
        scene
            .reply(
                shell.fixture_link(),
                diff(path.clone(), "selected historical line"),
            )
            .unwrap();
        shell.code_source_answer(answer(&mut scene, shell));
        let states = &shell.areas.workspace.code.changes.states;
        assert!(
            matches!(states.get(&path), Some(FileState::Read(DiffBody::Rows { rows, .. }))
            if rows.iter().any(|row| matches!(row, DiffRow::Line { line: LineKind::Added, text, .. }
                if text.as_ref() == "selected historical line")))
        );

        // The old picker callback cannot retarget the current comparison.
        shell.choose_history_commit(&request, &head.id, cx);
        assert_eq!(shell.areas.workspace.code.changes.scope, scope);
        scene.close(shell.fixture_link()).unwrap();
    });
}
