//! A restarted workspace Send reconciles by receipt without another send.

use super::*;
use vessel_app_link::attachments::{
    Files,
    local::{KeptFile, Manifest, PendingPrompt, Store},
    receipts::{ReceiptLookup, WorkspacePromptSource},
};
use vessel_proto::{
    ContentBlock, Delivered, Delivery, PROTOCOL_VERSION, ProtocolVersion,
    timeline::{ClientMessageId, PROMPT_RECEIPT_PROTOCOL},
};

#[gpui::test]
fn a_reopened_workspace_receipt_closes_only_the_exact_unedited_tab(app: &mut TestAppContext) {
    reconcile_workspace(app, false);
}

#[gpui::test]
fn a_reopened_workspace_receipt_preserves_newer_text_and_original_files(app: &mut TestAppContext) {
    reconcile_workspace(app, true);
}

fn reconcile_workspace(app: &mut TestAppContext, newer: bool) {
    let (shell, cx, mut state) = fixture(app);
    let source = DraftKey::from(state.reference);
    let sibling = DraftKey::from(WorkspaceDraftRef {
        draft: DraftId::random(),
        ..state.reference
    });
    let prompt = prepare_store(&shell, cx, &state, source, sibling);
    let supported = PROMPT_RECEIPT_PROTOCOL.unwrap_or(PROTOCOL_VERSION);
    let old = ProtocolVersion::new(supported.get().checked_sub(1).unwrap());
    shell.update_in(cx, |shell, _window, _cx| {
        shell.fleet.machines[0].protocol = Some(old);
    });
    open_session(&shell, cx, &mut state);
    if newer {
        shell.update_in(cx, |shell, _window, _cx| {
            let _kept = shell.areas.composer.drafts.keep(
                source,
                "a newer unsent revision",
                chrono::Utc::now(),
            );
        });
    }
    deliver(&shell, cx, &state);
    assert!(cx.debug_bounds("composer-recovered-prompt").is_some());
    shell.update_in(cx, |shell, _window, cx| {
        assert!(shell.composer_attachments_blocked(source));
        assert!(shell.composer_has_files(source));
        shell.fixture_reopened_lookup(supported, cx);
    });
    assert!(lookup_commands(&mut state).is_empty());

    shell.update_in(cx, |shell, _window, cx| {
        shell.fleet.machines[0].protocol = Some(supported);
        shell.fixture_reopened_lookup(supported, cx);
    });
    let queries = lookup_commands(&mut state);
    let [lookup] = queries.as_slice() else {
        panic!("the reopened workspace submitted one read-only observation");
    };
    assert_eq!(lookup.request, prompt.lookup().unwrap());
    assert_eq!(lookup.connection, state.request.context);
    shell.update_in(cx, |shell, _window, cx| {
        shell.fixture_reopened_receipt(lookup, None, supported, cx);
        assert!(shell.composer_attachments_blocked(source));
        assert!(shell.layout_tab_exists(&state.host, state.tab));
        shell.fixture_reopened_receipt(lookup, Some(Delivered::Started), supported, cx);
    });
    cx.run_until_parked();
    shell.read_with(cx, |shell, _cx| {
        assert!(!shell.composer_attachments_blocked(source));
        assert_eq!(shell.layout_tab_exists(&state.host, state.tab), newer);
        assert_eq!(shell.composer_has_files(source), newer);
        assert_eq!(
            shell.areas.composer.drafts.text(source),
            if newer { "a newer unsent revision" } else { "" }
        );
        assert!(shell.composer_has_files(sibling));
        assert_eq!(
            shell.areas.composer.drafts.text(sibling),
            "separate sibling"
        );
    });
    assert!(lookup_commands(&mut state).is_empty());
}

fn prepare_store(
    shell: &Entity<Shell>,
    cx: &mut VisualTestContext,
    state: &Cold,
    source: DraftKey,
    sibling: DraftKey,
) -> PendingPrompt {
    let path = std::env::temp_dir().join(format!("vessel-workspace-receipt-{}", state.session));
    let store = Store::at(&path).unwrap();
    let put = |name: &str| {
        store
            .put_bytes(
                name.parse().unwrap(),
                "text/plain".parse().unwrap(),
                b"fixture",
            )
            .unwrap()
    };
    let file = put("original.txt");
    let other = put("sibling.txt");
    let manifest = Manifest::new(vec![
        KeptFile {
            draft: source,
            record: file.record.clone(),
            unconfirmed: true,
        },
        KeptFile {
            draft: sibling,
            record: other.record.clone(),
            unconfirmed: false,
        },
    ])
    .unwrap();
    store.save_manifest(&manifest).unwrap();
    let text = "saved draft text".to_owned();
    let draft_at = shell.read_with(cx, |shell, _cx| {
        shell.areas.composer.drafts.capture(source, &text)
    });
    assert!(draft_at.is_some());
    let workspace = &state.snapshot.workspaces[0];
    let record = PendingPrompt {
        node: state.reference.node,
        session: SessionId::random(),
        message: ClientMessageId::random(),
        content: vec![ContentBlock::Text { text: text.clone() }],
        text,
        draft_at,
        workspace: Some(WorkspacePromptSource {
            target: state.reference,
            machine: HostAlias::parse("fixture").unwrap(),
            layout: state.host.clone(),
            tab: state.tab,
            root: workspace.root(),
            revision: workspace.revision,
        }),
        files: vec![file.record.clone()],
        delivery: Delivery::Start,
        identified: true,
    };
    store.begin_prompt(record.clone()).unwrap();
    drop(store);
    shell.update_in(cx, |shell, _window, _cx| {
        let _kept =
            shell
                .areas
                .composer
                .drafts
                .keep(sibling, "separate sibling", chrono::Utc::now());
        crate::areas::composer::restore_local_at(&mut shell.areas, Store::at(&path).unwrap())
            .unwrap();
    });
    record
}

fn lookup_commands(state: &mut Cold) -> Vec<ReceiptLookup> {
    std::iter::from_fn(|| state.commands.try_recv().ok())
        .filter_map(|command| {
            assert!(
                !matches!(
                    command,
                    Command::Create(_)
                        | Command::Prompt { .. }
                        | Command::Start { .. }
                        | Command::Files(Files::Prompt(_) | Files::Create(_))
                ),
                "reopening cannot start or resend"
            );
            if let Command::Files(Files::ObservePrompt(lookup)) = command {
                Some(*lookup)
            } else {
                None
            }
        })
        .collect()
}
