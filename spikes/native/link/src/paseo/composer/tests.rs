use super::*;

fn message() -> Message {
    Message {
        kind: RequestKind::Send,
        agent_id: AgentId::new("original-agent"),
        id: MessageId("one-send-id".to_owned()),
        text: "prompt".to_owned(),
        active_turn_behavior: ActiveTurnBehavior::Steer,
        images: Vec::new(),
        attachments: Vec::new(),
    }
}

#[test]
fn retry_keeps_the_body_and_receipt_identity() {
    let send = message();
    let body = serde_json::to_value(&send).unwrap();
    assert_eq!(
        body,
        serde_json::json!({
            "type": "send_agent_message_request",
            "agentId": "original-agent",
            "messageId": "one-send-id",
            "text": "prompt",
            "activeTurnBehavior": "steer",
            "images": [],
            "attachments": [],
        })
    );
    assert_eq!(serde_json::to_value(&send).unwrap(), body);
    let wrong_agent = serde_json::from_value(serde_json::json!({
        "agentId": "other-agent", "accepted": true, "error": null,
    }))
    .unwrap();
    assert!(matches!(
        send.receipt(wrong_agent),
        Err(SendError::WrongAgent)
    ));
}

#[test]
fn receipt_keeps_daemon_queue_and_refusal_distinct() {
    let send = message();
    let queued = serde_json::from_value(serde_json::json!({
        "agentId": "original-agent", "accepted": true, "deliveryStatus": "queued", "error": null,
    }))
    .unwrap();
    assert_eq!(send.receipt(queued).unwrap(), Receipt::Queued);
    let refused = serde_json::from_value(serde_json::json!({
        "agentId": "original-agent", "accepted": false, "error": "agent_request_outcome_unknown",
    }))
    .unwrap();
    assert!(matches!(
        send.receipt(refused),
        Err(SendError::Refused(reason)) if reason == "agent_request_outcome_unknown",
    ));
}

#[test]
fn debug_redacts_prompt_and_attachment_metadata() {
    let prepared = message();
    let debug = format!("{prepared:?}");
    assert!(!debug.contains("prompt"));
    assert!(!debug.contains("original-agent"));
    assert!(!debug.contains("one-send-id"));

    let attachment = Attachment::image("image/png", b"fixture bytes".to_vec(), 64).unwrap();
    let debug = format!("{attachment:?}");
    assert!(!debug.contains("pasted-image.png"));
    assert!(!debug.contains("image/png"));
    assert!(!debug.contains("fixture bytes"));
}
