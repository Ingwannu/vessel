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
        decode(&message, &SubscriptionId("some-other-slot".into()))
            .unwrap()
            .is_none()
    );
    let notice = decode(&message, &SubscriptionId("owned".into()))
        .unwrap()
        .unwrap();
    assert_eq!(notice.kind, AttentionKind::Plugin);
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
    let notice = decode(&message, &SubscriptionId("owned".into()))
        .unwrap()
        .unwrap();
    assert_eq!(notice.kind, AttentionKind::AgentPermission);
    assert!(notice.title.is_none());
    assert!(notice.occurred_at.is_some());
}
