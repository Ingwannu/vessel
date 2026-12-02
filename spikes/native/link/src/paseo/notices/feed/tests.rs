//! Subscription and category checks against the Paseo attention envelope.

use super::*;

#[test]
fn an_owned_plugin_preview_arrives_without_claiming_system_delivery() {
    let message = json!({
        "type": "plugin.notification",
        "payload": {
            "subscriptionId": "owned",
            "serverId": "fixture-daemon",
            "pluginId": "fixture",
            "notificationId": "n1",
            "title": "Gate Alert",
            "body": "Gate Delivery",
            "shouldNotify": false,
            "data": {"skipped": "plugin-specific payload"}
        }
    });
    assert!(
        decode(
            &message,
            &[SubscriptionId("some-other-slot".into())],
            "fixture-daemon"
        )
        .unwrap()
        .is_none()
    );
    let notice = decode(
        &message,
        &[SubscriptionId("owned".into())],
        "fixture-daemon",
    )
    .unwrap()
    .unwrap();
    assert_eq!(notice.kind, AttentionKind::Plugin);
    assert_eq!(notice.delivery, Delivery::Passive);
    assert_eq!(notice.title.as_deref(), Some("Gate Alert"));
    assert_eq!(notice.body.as_deref(), Some("Gate Delivery"));
    assert!(!format!("{notice:?}").contains("Gate Delivery"));
}

#[test]
fn agent_signal_can_use_local_copy_when_preview_is_absent() {
    let message = json!({
        "type": "agent_attention_required",
        "payload": {
            "subscriptionId": "owned",
            "agentId": "a1",
            "reason": "permission",
            "timestamp": "2026-12-02T04:00:00Z",
            "shouldNotify": false
        }
    });
    let notice = decode(
        &message,
        &[SubscriptionId("owned".into())],
        "fixture-daemon",
    )
    .unwrap()
    .unwrap();
    assert_eq!(notice.kind, AttentionKind::AgentPermission);
    assert!(notice.title.is_none());
    assert!(notice.occurred_at.is_some());
}

#[test]
fn a_notification_cannot_route_across_an_authenticated_host() {
    let mut message = json!({
        "type":"plugin.notification",
        "payload":{
            "subscriptionId":"owned",
            "serverId":"host-a",
            "pluginId":"fixture",
            "title":"Title",
            "body":"Body",
            "open":{"type":"agent","agentId":"exact/id"},
            "shouldNotify":true
        }
    });
    let slots = [SubscriptionId("owned".into())];
    let notice = decode(&message, &slots, "host-a").unwrap().unwrap();
    assert_eq!(notice.delivery, Delivery::Elected);
    assert_eq!(
        notice.agent.as_ref().map(NoticeAgent::as_str),
        Some("exact/id")
    );
    let foreign = decode(&message, &slots, "host-b").unwrap().unwrap();
    assert_eq!(foreign.delivery, Delivery::Passive);
    assert!(foreign.agent.is_none());
    let open = message.pointer_mut("/payload/open").unwrap();
    *open = json!({"type":"screen", "screenId":"ignored"});
    let unsupported = decode(&message, &slots, "host-a").unwrap().unwrap();
    assert!(unsupported.agent.is_none());
}

#[test]
fn a_contradictory_agent_preview_cannot_be_delivered_or_opened() {
    let message = json!({
        "type":"agent_attention_required",
        "payload":{
            "subscriptionId":"owned", "agentId":"agent-a", "reason":"permission",
            "timestamp":"2026-12-02T04:00:00Z", "shouldNotify":true,
            "notification":{"title":"Title", "body":"Body",
                "data":{"serverId":"host-a", "agentId":"agent-b"}}
        }
    });
    let notice = decode(&message, &[SubscriptionId("owned".into())], "host-a")
        .unwrap()
        .unwrap();
    assert_eq!(notice.delivery, Delivery::Passive);
    assert!(notice.agent.is_none());
}
