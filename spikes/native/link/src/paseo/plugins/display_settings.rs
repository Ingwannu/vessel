//! Native adapter to the pinned settings-example/display host document.
//! Paseo registers document RPCs, but it publishes no settings form schema.

use serde::{Deserialize, Serialize};
use serde_json::json;

use super::super::transport::{PaseoClient, PaseoGeneration};
use super::{
    ClientContribution, Plugin, PluginError, PluginId, marketplace::advertised, wire::payload,
};

const PLUGIN: &str = "settings-example";

/// The existing host-scoped groupBy choice registered by the example.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum GroupBy {
    /// Group by project.
    Project,
    /// Group by workspace.
    Workspace,
    /// Leave groups off.
    None,
}

/// Values serialized through the example's v1 Zod definition.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Values {
    /// Host title shared with other clients.
    pub title: String,
    /// How the plugin groups agents.
    pub group_by: GroupBy,
    /// Whether the plugin shows metadata.
    pub show_metadata: bool,
}

/// An opaque revision with its currently saved values.
#[derive(Clone, Debug)]
pub struct Snapshot {
    revision: String,
    /// Original or confirmed settings values.
    pub values: Values,
}

/// The example must be published by this host, with the original runtime ID.
#[must_use]
pub fn supports(plugin: &Plugin) -> bool {
    plugin.id.as_str() == PLUGIN && plugin.contribution == Some(ClientContribution::Published)
}

fn require(
    client: &PaseoClient,
    generation: PaseoGeneration,
    id: &PluginId,
) -> Result<(), PluginError> {
    if id.as_str() == PLUGIN && advertised(client, generation)?.plugin_settings {
        return Ok(());
    }
    Err(PluginError::UnsupportedContribution)
}

#[derive(Deserialize)]
struct Output<T> {
    output: T,
}

#[derive(Deserialize)]
#[serde(tag = "status", rename_all = "lowercase")]
enum ReadReply {
    Ready { revision: String, values: Values },
    Invalid,
}

#[derive(Deserialize)]
#[serde(tag = "status", rename_all = "lowercase")]
enum WriteReply {
    Saved { revision: String, values: Values },
    Conflict,
    Invalid,
}

/// Load the exact example's host settings and revision.
/// # Errors
/// Returns permission, unavailable/invalid document, or transport errors.
pub async fn read(
    client: &PaseoClient,
    generation: PaseoGeneration,
    id: &PluginId,
) -> Result<Snapshot, PluginError> {
    require(client, generation, id)?;
    let response = client.request_on(generation, json!({ "type": "plugin.rpc.invoke.request", "pluginId": id.as_str(), "method": "settings.display.read", "input": {} }), "plugin.rpc.invoke.response").await?;
    match payload::<Output<ReadReply>>(response)?.output {
        ReadReply::Ready { revision, values } => Ok(Snapshot { revision, values }),
        ReadReply::Invalid => Err(PluginError::InvalidSettings),
    }
}

/// Save the host document against the original revision. A conflict requires
/// rereading the document and reconciling the draft deliberately.
/// # Errors
/// Returns validation, conflict, permission, or uncertain transport errors.
pub async fn save(
    client: &PaseoClient,
    generation: PaseoGeneration,
    id: &PluginId,
    original: &Snapshot,
    mut values: Values,
) -> Result<Snapshot, PluginError> {
    require(client, generation, id)?;
    let title = values.title.trim();
    if title.is_empty() || title.encode_utf16().count() > 40 {
        return Err(PluginError::InvalidSettings);
    }
    values.title = title.to_owned();
    let response = client.request_on(generation, json!({ "type": "plugin.rpc.invoke.request", "pluginId": id.as_str(), "method": "settings.display.write", "input": { "revision": original.revision, "values": values } }), "plugin.rpc.invoke.response").await?;
    match payload::<Output<WriteReply>>(response)?.output {
        WriteReply::Saved { revision, values } => Ok(Snapshot { revision, values }),
        WriteReply::Conflict => Err(PluginError::SettingsConflict),
        WriteReply::Invalid => Err(PluginError::InvalidSettings),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_settings_use_the_v1_revision_and_typed_choice() {
        let read = payload::<Output<ReadReply>>(json!({ "payload": { "output": {
            "status": "ready", "revision": "revision-1", "values": {
                "title": "Agent monitor", "groupBy": "workspace", "showMetadata": false
            }
        } } }));
        assert!(
            matches!(read, Ok(Output { output: ReadReply::Ready { values, .. } }) if values.group_by == GroupBy::Workspace && !values.show_metadata)
        );
        let write = payload::<Output<WriteReply>>(json!({ "payload": { "output": {
            "status": "conflict", "error": "the host changed"
        } } }));
        assert!(matches!(
            write,
            Ok(Output {
                output: WriteReply::Conflict
            })
        ));
    }
}
