//! Reopen on the ordinary sidebar route after loading a native byte checkpoint.

use super::*;
use vessel_app_link::attachments::local::{KeptFile, Manifest, Store};
use vessel_app_view::layout::{CloseScope, LayoutAction};

#[gpui::test]
fn workspace_draft_restart_reopens_exact_text_and_bytes_then_close_abandons_only_that_tab(
    app: &mut TestAppContext,
) {
    let (shell, cx, mut state) = fixture(app);
    let key = DraftKey::from(state.reference);
    let sibling = DraftKey::from(WorkspaceDraftRef {
        draft: DraftId::random(),
        ..state.reference
    });
    let path = std::env::temp_dir().join(format!("vessel-workspace-draft-{}", state.session));
    let store = Store::at(&path).unwrap();
    let original = store
        .put_bytes(
            "workspace.txt".parse().unwrap(),
            "text/plain".parse().unwrap(),
            b"local draft bytes",
        )
        .unwrap();
    let other = store
        .put_bytes(
            "sibling.txt".parse().unwrap(),
            "text/plain".parse().unwrap(),
            b"sibling bytes",
        )
        .unwrap();
    let manifest = Manifest::new(vec![
        KeptFile {
            draft: key,
            record: original.record.clone(),
            unconfirmed: false,
        },
        KeptFile {
            draft: sibling,
            record: other.record.clone(),
            unconfirmed: false,
        },
    ])
    .unwrap();
    store.save_manifest(&manifest).unwrap();
    drop(store);
    shell.update_in(cx, |shell, _window, _cx| {
        let _kept = shell
            .areas
            .composer
            .drafts
            .keep(sibling, "sibling text", chrono::Utc::now());
        crate::areas::composer::restore_local_at(&mut shell.areas, Store::at(&path).unwrap())
            .unwrap();
    });
    open_session(&shell, cx, &mut state);
    deliver(&shell, cx, &state);
    assert!(cx.debug_bounds("composer-file-0").is_some());
    let saved = shell.update_in(cx, |shell, window, cx| {
        let field = shell
            .workspace_draft_field(&state.reference.workspace_key(), state.reference.draft)
            .unwrap();
        assert_eq!(field.text(cx), "saved draft text");
        assert!(shell.composer_has_files(key));
        assert_eq!(
            shell.layout_selected_tab(&state.host, window),
            Some((state.tab, Target::WorkspaceDraft(state.reference)))
        );
        assert!(shell.run_layout_action(LayoutAction::Close(CloseScope::Current), window, cx));
        assert!(!shell.layout_tab_exists(&state.host, state.tab));
        assert!(shell.areas.composer.drafts.is_abandoned(key));
        assert_eq!(shell.areas.composer.drafts.text(key), "");
        assert!(!shell.composer_has_files(key));
        assert!(shell.composer_has_files(sibling));
        assert_eq!(shell.areas.composer.drafts.text(sibling), "sibling text");
        shell.areas.composer.drafts.clone()
    });
    assert!(
        std::iter::from_fn(|| state.commands.try_recv().ok()).all(|command| !matches!(
            command,
            Command::Prompt { .. }
                | Command::Start { .. }
                | Command::Create(_)
                | Command::Files(
                    vessel_app_link::attachments::Files::Prompt(_)
                        | vessel_app_link::attachments::Files::Create(_)
                )
        ))
    );
    // The close's text checkpoint can reach disk before its attachment
    // write. Reopen a different Shell against the previous byte manifest.
    let (restarted, restart_cx) = app.add_window_view(Shell::without_io);
    restarted.update_in(restart_cx, |shell, _window, _cx| {
        shell.areas.composer.drafts = saved;
        crate::areas::composer::restore_local_at(&mut shell.areas, Store::at(&path).unwrap())
            .unwrap();
        assert!(!shell.composer_has_files(key));
        assert!(shell.composer_has_files(sibling));
        assert_eq!(shell.areas.composer.drafts.text(sibling), "sibling text");
    });
}
