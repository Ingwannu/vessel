use super::*;
use crate::paseo::composer::interaction::{Answer, Snapshot};

#[test]
fn exact_permission_scope_survives_serialization_and_reply_filtering() {
    let snapshot: Snapshot = serde_json::from_value(serde_json::json!({
        "pendingPermissions": [{
            "id": "original-request",
            "name": "run a command",
            "kind": "tool",
            "actions": [
                {"id": "always", "label": "Always allow", "behavior": "allow"},
                {"id": "session", "label": "Allow this session", "behavior": "allow"},
                {"id": "deny", "label": "Reject", "behavior": "deny"}
            ]
        }]
    }))
    .unwrap();
    let permission = &snapshot.pending_permissions[0];
    let agent_id = AgentId::new("original-agent");
    let decision = permission.actions[1].response().unwrap();
    let answer = AnswerRequest {
        kind: RequestKind::Permission,
        agent_id: &agent_id,
        request_id: &permission.id,
        response: &decision.0,
    };
    assert_eq!(
        serde_json::to_value(answer).unwrap(),
        serde_json::json!({
            "type": "agent_permission_response",
            "agentId": "original-agent",
            "requestId": "original-request",
            "response": {"behavior": "allow", "selectedActionId": "session"}
        })
    );

    let reply = |agent, scope, owner: Option<&str>| {
        serde_json::json!({
            "type": "agent_permission_resolved",
            "payload": {
                "agentId": agent, "requestId": "original-request", "subscriptionId": owner,
                "resolution": {"behavior": "allow", "selectedActionId": scope}
            }
        })
    };
    for message in [
        reply("other-agent", "session", None),
        reply("original-agent", "always", None),
        reply("original-agent", "session", Some("directory-observer")),
    ] {
        assert!(
            permission_reply(&message, &agent_id, &permission.id, &decision.0)
                .unwrap()
                .is_none()
        );
    }
    let direct = reply("original-agent", "session", None);
    assert!(matches!(
        permission_reply(&direct, &agent_id, &permission.id, &decision.0),
        Ok(Some(Ok(())))
    ));
}

#[test]
fn question_preserves_input_and_encodes_only_explicit_answers() {
    let snapshot: Snapshot = serde_json::from_value(serde_json::json!({
        "pendingPermissions": [{
            "id": "questions",
            "name": "request_user_input",
            "kind": "question",
            "input": {
                "providerMetadata": {"token": "fixture-only"},
                "questions": [
                    {"header": "surface", "question": "Which surface?", "options": [{"label": "Desktop"}]},
                    {"header": "checks", "question": "Which checks?", "options": [{"label": "lint"}], "multiSelect": true, "isOther": true}
                ]
            }
        }]
    }))
    .unwrap();
    let permission = &snapshot.pending_permissions[0];
    let form = permission.form().unwrap();
    assert!(
        permission
            .answer(&form, &[Answer::default(), Answer::default()])
            .is_none()
    );
    let decision = permission
        .answer(
            &form,
            &[
                Answer {
                    selections: vec![0],
                    text: String::new(),
                },
                Answer {
                    selections: vec![0],
                    text: " smoke ".to_owned(),
                },
            ],
        )
        .unwrap();
    let payload = serde_json::to_value(decision.0).unwrap();
    assert_eq!(
        payload.pointer("/updatedInput/answers/surface"),
        Some(&serde_json::json!("Desktop"))
    );
    assert_eq!(
        payload.pointer("/updatedInput/answers/checks"),
        Some(&serde_json::json!("lint, smoke"))
    );
    assert_eq!(
        payload.pointer("/updatedInput/providerMetadata/token"),
        Some(&serde_json::json!("fixture-only"))
    );
    assert!(payload.get("selectedActionId").is_none());
    assert!(!format!("{snapshot:?}").contains("fixture-only"));
}

#[test]
fn secret_question_preserves_the_masking_flag() {
    let snapshot: Snapshot = serde_json::from_value(serde_json::json!({
        "pendingPermissions": [{
            "id": "secret",
            "name": "request_user_input",
            "kind": "question",
            "input": {
                "questions": [{
                    "header": "token", "question": "Enter a token", "options": [], "isSecret": true
                }]
            }
        }]
    }))
    .unwrap();
    assert!(snapshot.pending_permissions[0].form().unwrap().questions[0].is_secret());
}

#[test]
fn blank_optional_choice_is_omitted_but_text_only_question_sends_empty_string() {
    let snapshot: Snapshot = serde_json::from_value(serde_json::json!({
        "pendingPermissions": [{
            "id": "optional",
            "name": "request_user_input",
            "kind": "question",
            "input": {
                "questions": [
                    {"header": "choice", "question": "Choose or skip", "options": [{"label": "Desktop"}], "allowOther": true, "allowEmpty": true},
                    {"header": "text", "question": "Optional text", "options": [], "allowEmpty": true}
                ]
            }
        }]
    }))
    .unwrap();
    let permission = &snapshot.pending_permissions[0];
    let form = permission.form().unwrap();
    let decision = permission
        .answer(&form, &[Answer::default(), Answer::default()])
        .unwrap();
    let payload = serde_json::to_value(decision.0).unwrap();
    assert_eq!(
        payload.pointer("/updatedInput/answers"),
        Some(&serde_json::json!({"text": ""}))
    );
}
