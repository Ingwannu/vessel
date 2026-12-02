//! Reply-shape and inventory regressions against the v1 session schema.

use serde_json::json;

use super::{Catalog, ClientContribution, Installed, PluginStatus, WireLogs, payload, reconcile};

#[test]
fn configured_status_and_catalog_are_independent() {
    let list = payload::<Installed>(json!({
        "type": "plugin.list.response",
        "payload": { "requestId": "list-1", "plugins": [
            { "id": "failed", "path": "/fixture/failed", "enabled": true, "status": "failed", "error": "fixture failed" },
            { "id": "disabled", "path": "/fixture/disabled", "enabled": false, "status": "disabled" },
            { "id": "configured", "path": "/fixture/configured", "enabled": true, "status": "running" }
        ] }
    }));
    let catalog = payload::<Catalog>(json!({
        "type": "plugin.catalog.get.response",
        "payload": { "requestId": "catalog-1", "plugins": [
            { "id": "builtin", "clientBundle": "fixture source", "clientBundleHash": "hash" },
            { "id": "configured", "clientBundle": "" },
            { "id": "disabled", "clientBundle": "earlier revision" },
            { "id": "unspecified" }
        ] }
    }));
    let inventory = reconcile(list, catalog);
    assert!(inventory.installations_error.is_none());
    assert!(inventory.catalog_error.is_none());
    let rows: Vec<_> = inventory
        .plugins
        .iter()
        .map(|row| {
            (
                row.id.as_str(),
                row.status,
                row.contribution,
                row.failure.as_deref(),
            )
        })
        .collect();
    assert_eq!(
        rows,
        [
            (
                "builtin",
                PluginStatus::Running,
                Some(ClientContribution::Published),
                None
            ),
            (
                "configured",
                PluginStatus::Running,
                Some(ClientContribution::DaemonOnly),
                None
            ),
            ("disabled", PluginStatus::Disabled, None, None),
            ("failed", PluginStatus::Failed, None, Some("fixture failed")),
            (
                "unspecified",
                PluginStatus::Running,
                Some(ClientContribution::Unspecified),
                None
            ),
        ]
    );
}

#[test]
fn invalid_configured_identity_leaves_the_catalog_visible() {
    let list = payload::<Installed>(json!({ "payload": { "plugins": [
        { "id": "../invalid", "enabled": true, "status": "running" }
    ] } }));
    let catalog = payload::<Catalog>(json!({ "payload": { "plugins": [
        { "id": "kept", "clientBundle": "" }
    ] } }));
    let inventory = reconcile(list, catalog);
    assert!(inventory.installations_error.is_some());
    assert!(inventory.catalog_error.is_none());
    assert_eq!(
        inventory.plugins.first().map(|row| row.id.as_str()),
        Some("kept")
    );
}

#[test]
#[expect(
    clippy::panic_in_result_fn,
    reason = "fixtures return decode errors and assert the wire result"
)]
fn enablement_ack_is_for_the_exact_plugin_and_uses_configured_state()
-> Result<(), super::PluginError> {
    let plugin = serde_json::from_value(json!("fixture")).map_err(super::PluginError::Response)?;
    let reply = |id| {
        json!({ "type": "plugin.enable.response", "payload": {
        "requestId": "change-1",
        "plugin": { "id": id, "enabled": true, "status": "disabled", "path": "/fixture" }
    } })
    };
    assert_eq!(
        super::wire::enablement_reply(&plugin, reply("fixture"))?,
        super::Enablement::Enabled
    );
    assert!(matches!(
        super::wire::enablement_reply(&plugin, reply("another-plugin")),
        Err(super::PluginError::WrongPlugin)
    ));
    Ok(())
}

#[test]
#[expect(
    clippy::panic_in_result_fn,
    reason = "fixtures return decode errors and assert the wire result"
)]
fn log_reply_keeps_the_daemon_order_and_stream() -> Result<(), super::PluginError> {
    let raw = json!({ "type": "plugin.logs.get.response", "payload": {
        "requestId": "logs-1", "pluginId": "fixture",
        "entries": [
            { "sequence": 1, "timestamp": "2026-12-02T00:00:00.000Z", "stream": "stdout", "message": "test start" },
            { "sequence": 2, "timestamp": "2026-12-02T00:00:00.001Z", "stream": "stderr", "message": "test details" }
        ]
    } });
    let logs = payload::<WireLogs>(raw)?;
    assert_eq!(logs.plugin_id.as_str(), "fixture");
    let messages: Vec<_> = logs
        .entries
        .iter()
        .map(|line| (line.stream, line.message.as_str()))
        .collect();
    assert_eq!(
        messages,
        [
            (super::LogStream::Stdout, "test start"),
            (super::LogStream::Stderr, "test details")
        ]
    );
    Ok(())
}
