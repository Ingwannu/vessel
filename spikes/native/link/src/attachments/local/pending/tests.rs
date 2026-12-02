use super::*;
use vessel_app_view::composer::drafts::Kept;

#[test]
fn pending_payload_survives_restart_until_the_exact_acknowledgement_and_local_checkpoint() {
    let path = std::env::temp_dir().join(format!("vessel-pending-{}", SessionId::random()));
    let store = Store::at(&path).unwrap();
    let file = store
        .put_bytes(
            "proof.txt".parse().unwrap(),
            "text/plain".parse().unwrap(),
            b"fixture",
        )
        .unwrap();
    let session = SessionId::random();
    let at = Utc::now();
    let record = PendingPrompt {
        node: NodeId::random(),
        session,
        message: ClientMessageId::random(),
        draft_at: Some(at),
        workspace: None,
        text: "original text".to_owned(),
        content: vec![ContentBlock::Text {
            text: "original text".to_owned(),
        }],
        files: vec![file.record.clone()],
        delivery: Delivery::Queue,
        identified: false,
    };
    store.begin_prompt(record.clone()).unwrap();
    drop(file);
    drop(store);

    let reopened = Store::at(&path).unwrap();
    let saved = reopened.pending_prompts().unwrap();
    let [held] = saved.as_slice() else {
        panic!("one durable owner")
    };
    assert_eq!(&held.prompt, &record);
    assert_eq!(held.accepted, None);
    assert!(reopened.get(&held.prompt.files[0]).is_ok());
    assert!(!format!("{held:?}").contains("original text"));

    let other = PendingPrompt {
        message: ClientMessageId::random(),
        ..record.clone()
    };
    assert!(reopened.begin_prompt(other.clone()).is_err());
    assert!(reopened.accept_prompt(&other, Delivered::Started).is_err());
    assert_eq!(reopened.pending_prompts().unwrap()[0].accepted, None);
    reopened.accept_prompt(&record, Delivered::Started).unwrap();
    drop(reopened);

    let reopened = Store::at(&path).unwrap();
    assert_eq!(
        reopened.pending_prompts().unwrap()[0].accepted,
        Some(Delivered::Started)
    );
    let mut drafts = Drafts::default();
    let key = DraftKey::Session { session };
    assert_eq!(drafts.keep(key, &record.text, at), Kept::Kept);
    reopened.compact_prompts(&drafts).unwrap();
    assert_eq!(reopened.pending_prompts().unwrap().len(), 1);
    drafts.settle(key, &record.text, at);
    reopened.compact_prompts(&drafts).unwrap();
    assert!(reopened.pending_prompts().unwrap().is_empty());
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn receipt_lookup_compares_original_payload_and_authenticated_node_after_reopen() {
    let path = std::env::temp_dir().join(format!("vessel-observed-{}", SessionId::random()));
    let original = PendingPrompt {
        node: NodeId::random(),
        session: SessionId::random(),
        message: ClientMessageId::random(),
        text: "exact words".to_owned(),
        draft_at: None,
        workspace: None,
        content: vec![ContentBlock::Text {
            text: "exact words".to_owned(),
        }],
        files: Vec::new(),
        delivery: Delivery::Start,
        identified: true,
    };
    let before = Store::at(&path).unwrap();
    before.begin_prompt(original.clone()).unwrap();
    drop(before);
    let store = Store::at(&path).unwrap();
    let exact = original.lookup().unwrap();
    let mut different = exact.clone();
    different.request.content.clear();
    assert!(
        store
            .accept_observed(original.node, &different, Delivered::Started)
            .is_err()
    );
    assert!(
        store
            .accept_observed(NodeId::random(), &exact, Delivered::Started)
            .is_err()
    );
    assert_eq!(store.pending_prompts().unwrap()[0].accepted, None);
    store
        .accept_observed(original.node, &exact, Delivered::Started)
        .unwrap();
    store
        .accept_observed(original.node, &exact, Delivered::Started)
        .unwrap();
    assert_eq!(
        store.pending_prompts().unwrap()[0].accepted,
        Some(Delivered::Started)
    );
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn session_only_checkpoint_without_receipt_fields_keeps_an_unknown_legacy_send() {
    let node = NodeId::random();
    let session = SessionId::random();
    let message = ClientMessageId::random();
    let old = serde_json::json!({
        "node": node,
        "session": session,
        "message": message,
        "text": "kept old prompt",
        "draft_at": null,
        "content": [{"type": "text", "text": "kept old prompt"}],
        "files": [],
        "delivery": "start",
    });
    let prompt: PendingPrompt = serde_json::from_value(old).unwrap();
    assert_eq!(prompt.draft_key(), DraftKey::Session { session });
    assert_eq!(prompt.node, node);
    assert_eq!(prompt.message, message);
    assert!(!prompt.identified);
    assert!(prompt.lookup().is_none());
}
