//! Closed native contribution capabilities and actual v1 RPC envelopes.

use serde_json::json;

use super::{NativeContribution, PluginId, counter_reply, increment_request};
use crate::paseo::plugins::{ClientContribution, Plugin, PluginError, PluginStatus};

fn plugin(
    id: &str,
    status: PluginStatus,
    contribution: ClientContribution,
) -> Result<Plugin, PluginError> {
    Ok(Plugin {
        id: serde_json::from_value(json!(id)).map_err(PluginError::Response)?,
        status,
        contribution: Some(contribution),
        name: None,
        description: None,
        failure: None,
        enablement: None,
        listing: None,
    })
}

#[test]
#[expect(
    clippy::panic_in_result_fn,
    reason = "fixtures return decode errors and assert the wire result"
)]
fn catalog_exposes_only_exact_running_client_contributions() -> Result<(), PluginError> {
    use ClientContribution::{DaemonOnly, Published};
    use PluginStatus::{Disabled, Running};
    for (id, status, bundle, expected) in [
        (
            "host-agents",
            Running,
            Published,
            Some(NativeContribution::HostAgents),
        ),
        (
            "sidebar-views",
            Running,
            Published,
            Some(NativeContribution::WorkspaceSidebar),
        ),
        (
            "local-example",
            Running,
            Published,
            Some(NativeContribution::WorkspaceCounter),
        ),
        ("local-example", Running, DaemonOnly, None),
        ("sidebar-views", Disabled, Published, None),
        ("local-example-copy", Running, Published, None),
        ("markdown-panel", Running, Published, None),
    ] {
        assert_eq!(
            NativeContribution::for_plugin(&plugin(id, status, bundle)?),
            expected
        );
    }
    Ok(())
}

#[test]
#[expect(
    clippy::panic_in_result_fn,
    reason = "fixtures return decode errors and assert the wire result"
)]
fn counter_request_and_reply_cannot_expand_the_native_action() -> Result<(), PluginError> {
    let supported: PluginId =
        serde_json::from_value(json!("local-example")).map_err(PluginError::Response)?;
    let unsupported: PluginId =
        serde_json::from_value(json!("another-plugin")).map_err(PluginError::Response)?;
    let (request, kind) = increment_request(&supported, 14)?;
    assert_eq!(kind, "plugin.rpc.invoke.response");
    assert_eq!(
        request,
        json!({ "type": "plugin.rpc.invoke.request", "pluginId": "local-example", "method": "increment", "input": { "value": 14 } })
    );
    assert!(matches!(
        increment_request(&unsupported, 14),
        Err(PluginError::UnsupportedContribution)
    ));

    let answer = |output| json!({ "type": "plugin.rpc.invoke.response", "payload": { "requestId": "counter-1", "output": output } });
    let value = counter_reply(answer(
        json!({ "value": 15, "handledBy": "plugin subprocess", "open": { "type": "web" } }),
    ))?;
    assert_eq!(value.value, 15);
    assert_eq!(value.handled_by, "plugin subprocess");
    assert!(matches!(
        counter_reply(answer(json!({ "html": "<div>Unsupported</div>" }))),
        Err(PluginError::Response(_))
    ));
    assert!(matches!(
        counter_reply(answer(
            json!({ "value": "15", "handledBy": "plugin subprocess" })
        )),
        Err(PluginError::Response(_))
    ));
    Ok(())
}
