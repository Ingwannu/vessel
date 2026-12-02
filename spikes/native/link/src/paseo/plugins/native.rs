//! Allowlisted native adapters for pinned fork contributions. A live plugin
//! ID selects compiled GPUI presentation and fixed, typed host calls.

use serde::Deserialize;
use serde_json::json;
use vessel_proto::plugins::PluginStatus;

use super::super::transport::{PaseoClient, PaseoGeneration};
use super::{ClientContribution, Plugin, PluginError, PluginId, wire::payload};

/// The finite set of v1 client contributions that have native renderers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeContribution {
    /// The `host-agents/main` screen from the `hosts` example.
    HostAgents,
    /// The `sidebar-views/workspaces` view from the sidebar examples.
    WorkspaceSidebar,
    /// The `local-example/counter` workspace panel from the local example.
    WorkspaceCounter,
}

impl NativeContribution {
    /// Exact runtime plugin ID, scoped independently to each daemon.
    #[must_use]
    pub const fn plugin_id(self) -> &'static str {
        match self {
            Self::HostAgents => "host-agents",
            Self::WorkspaceSidebar => "sidebar-views",
            Self::WorkspaceCounter => "local-example",
        }
    }

    /// Exact ID passed by the audited `addScreen`, `addSidebarView`, or
    /// `addWorkspacePanel` registration.
    #[must_use]
    pub const fn contribution_id(self) -> &'static str {
        match self {
            Self::HostAgents => "main",
            Self::WorkspaceSidebar => "workspaces",
            Self::WorkspaceCounter => "counter",
        }
    }

    /// The route exists only while the exact plugin is running and its
    /// client entry is published by the selected authenticated daemon.
    #[must_use]
    pub fn for_plugin(plugin: &Plugin) -> Option<Self> {
        if plugin.status != PluginStatus::Running
            || plugin.contribution != Some(ClientContribution::Published)
        {
            return None;
        }
        [
            Self::HostAgents,
            Self::WorkspaceSidebar,
            Self::WorkspaceCounter,
        ]
        .into_iter()
        .find(|adapter| adapter.plugin_id() == plugin.id.as_str())
    }

    fn require(self, plugin: &PluginId) -> Result<(), PluginError> {
        if self.plugin_id() == plugin.as_str() {
            return Ok(());
        }
        Err(PluginError::UnsupportedContribution)
    }
}

/// The selected-host page returned by the `host-agents` list button.
#[derive(Debug)]
pub struct ListedAgents {
    /// Number of agents actually returned in this page.
    pub count: usize,
    /// A continuation exists, so the count is for this page only.
    pub has_more: bool,
}

/// Run the selected-host query used by the `host-agents/main` screen.
///
/// # Errors
/// Returns a capability error for any other installation ID, or the real
/// request/decode failure for this host generation.
pub async fn list_host_agents(
    client: &PaseoClient,
    generation: PaseoGeneration,
    plugin: &PluginId,
) -> Result<ListedAgents, PluginError> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct PageInfo {
        has_more: bool,
    }
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct AgentPage {
        entries: Vec<serde::de::IgnoredAny>,
        page_info: PageInfo,
    }

    NativeContribution::HostAgents.require(plugin)?;
    let reply = client
        .request_on(
            generation,
            json!({ "type": "fetch_agents_request" }),
            "fetch_agents_response",
        )
        .await?;
    let page: AgentPage = payload(reply)?;
    Ok(ListedAgents {
        count: page.entries.len(),
        has_more: page.page_info.has_more,
    })
}

/// The JSON output of the pinned `local-example` increment handler.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CounterValue {
    /// Counter confirmed by the plugin subprocess.
    pub value: u32,
    /// Daemon-provided handler label, displayed as text.
    pub handled_by: String,
}

/// Execute only the known `increment` action on `local-example`. Arbitrary
/// methods, schema discovery and binary or web payloads have no native path.
///
/// # Errors
/// Refuses any other installation ID and returns the actual connection or
/// payload error when the daemon cannot supply a typed counter value.
pub async fn increment_counter(
    client: &PaseoClient,
    generation: PaseoGeneration,
    plugin: &PluginId,
    value: u32,
) -> Result<CounterValue, PluginError> {
    let (message, response_type) = increment_request(plugin, value)?;
    let response = client
        .request_on(generation, message, response_type)
        .await?;
    counter_reply(response)
}

fn increment_request(
    plugin: &PluginId,
    value: u32,
) -> Result<(serde_json::Value, &'static str), PluginError> {
    NativeContribution::WorkspaceCounter.require(plugin)?;
    Ok((
        json!({ "type": "plugin.rpc.invoke.request", "pluginId": plugin.as_str(), "method": "increment", "input": { "value": value } }),
        "plugin.rpc.invoke.response",
    ))
}

fn counter_reply(response: serde_json::Value) -> Result<CounterValue, PluginError> {
    #[derive(Deserialize)]
    struct Reply {
        output: CounterValue,
    }
    let reply: Reply = payload(response)?;
    Ok(reply.output)
}

#[cfg(test)]
mod tests;
