//! Vessel 1.0 plugin inventory and diagnostics. The daemon owns plugin
//! execution. The GPUI client consumes typed, inert catalog metadata.

mod catalog_changes;
pub mod display_settings;
pub mod marketplace;
mod native;
mod wire;

use std::{collections::BTreeMap, fmt};

use serde_json::json;
use vessel_proto::plugins::PluginStatus;

use super::transport::{PaseoClient, PaseoError, PaseoGeneration};
use wire::{Catalog, Installed, WireLogs, payload};

pub use catalog_changes::CatalogChanges;
pub use native::{
    CounterValue, ListedAgents, NativeContribution, increment_counter, list_host_agents,
};
pub use wire::{ClientContribution, LogEntry, LogStream, PluginId};

/// A plugin request failed before a usable response was received.
#[derive(Debug, thiserror::Error)]
pub enum PluginError {
    /// The authenticated connection refused or lost the request.
    #[error(transparent)]
    Transport(#[from] PaseoError),
    /// The daemon sent a response outside the supported schema.
    #[error("invalid plugin response")]
    Response(#[source] serde_json::Error),
    /// The response names a different plugin from the requested one.
    #[error("plugin response does not name the requested plugin")]
    WrongPlugin,
    /// The selected plugin ID has no native adapter for this action.
    #[error("plugin contribution is unavailable in GPUI")]
    UnsupportedContribution,
    /// The directory must be an absolute path on the selected host.
    #[error("enter an absolute plugin directory")]
    InvalidSource,
    /// The daemon returned a state different from the requested change.
    #[error("the plugin change could not be confirmed")]
    Unconfirmed,
    /// The saved or proposed plugin settings document is invalid.
    #[error("invalid plugin settings")]
    InvalidSettings,
    /// The host's settings revision changed while the editor was open.
    #[error("plugin settings changed on the host")]
    SettingsConflict,
}

/// The configured enablement of an installation or the host-wide switch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Enablement {
    /// The installation is configured to be enabled.
    Enabled,
    /// The installation is configured to be disabled.
    Disabled,
}

impl Enablement {
    /// Operation offered for the currently configured state.
    #[must_use]
    pub const fn toggled(self) -> Self {
        match self {
            Self::Enabled => Self::Disabled,
            Self::Disabled => Self::Enabled,
        }
    }
}

impl From<bool> for Enablement {
    fn from(enabled: bool) -> Self {
        if enabled {
            Self::Enabled
        } else {
            Self::Disabled
        }
    }
}

/// A row may be present in either daemon source. Built-ins can publish a
/// catalog entry even when the configured list is empty.
pub struct Plugin {
    /// The installed or daemon-published plugin identity.
    pub id: PluginId,
    /// The configured manifest's display name, when supplied.
    pub name: Option<String>,
    /// The configured manifest's description, when supplied.
    pub description: Option<String>,
    /// Status reported by the install list or implied by catalog presence.
    pub status: PluginStatus,
    /// Configured enablement. Built-ins have no mutable installation row.
    pub enablement: Option<Enablement>,
    /// The daemon's explanation for a failed configured installation.
    pub failure: Option<String>,
    /// A live publication, when visible in the daemon's contribution catalog.
    pub contribution: Option<ClientContribution>,
    /// Registry listing identity, if the daemon installed it from a registry.
    pub listing: Option<marketplace::ListingId>,
}

impl fmt::Debug for Plugin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Plugin")
            .field("id", &self.id)
            .field("status", &self.status)
            .field("enablement", &self.enablement)
            .field("contribution", &self.contribution)
            .finish_non_exhaustive()
    }
}

/// The two requests have independent failures. A failed catalog read still
/// leaves configured statuses available, and vice versa.
#[derive(Debug)]
#[must_use]
pub struct Inventory {
    /// Rows reconciled by plugin id and sorted in that order.
    pub plugins: Vec<Plugin>,
    /// A failure to read configured installations, if any.
    pub installations_error: Option<PluginError>,
    /// A failure to read live publications, if any.
    pub catalog_error: Option<PluginError>,
}

/// Discover configured plugins and live publications on the same authenticated
/// generation. No bundle is executed, persisted, or returned to the app.
pub async fn inventory(client: &PaseoClient, generation: PaseoGeneration) -> Inventory {
    // The TypeScript client requests each source independently, and built-ins
    // occur only in the catalog. Neither reply may stand in for the other.
    let (installed, catalog) = tokio::join!(
        read::<Installed>(client, generation, "plugin.list"),
        read::<Catalog>(client, generation, "plugin.catalog.get"),
    );
    reconcile(installed, catalog)
}

async fn read<T: serde::de::DeserializeOwned>(
    client: &PaseoClient,
    generation: PaseoGeneration,
    method: &str,
) -> Result<T, PluginError> {
    let response_type = format!("{method}.response");
    let response = client
        .request_on(
            generation,
            json!({ "type": format!("{method}.request") }),
            &response_type,
        )
        .await?;
    payload(response)
}

fn reconcile(
    installed: Result<Installed, PluginError>,
    catalog: Result<Catalog, PluginError>,
) -> Inventory {
    let mut rows = BTreeMap::new();
    let installations_error = installed
        .map(|list| {
            for plugin in list.plugins {
                let id = plugin.id;
                let _previous = rows.insert(
                    id.clone(),
                    Plugin {
                        id,
                        name: plugin.name,
                        description: plugin.description,
                        status: plugin.status,
                        enablement: Some(plugin.enabled.into()),
                        failure: plugin.error,
                        contribution: None,
                        listing: plugin.listing,
                    },
                );
            }
        })
        .err();
    let catalog_error = catalog
        .map(|catalog| {
            for entry in catalog.plugins {
                let row = rows.entry(entry.id.clone()).or_insert_with(|| Plugin {
                    id: entry.id,
                    name: None,
                    description: None,
                    status: PluginStatus::Running,
                    enablement: None,
                    failure: None,
                    contribution: None,
                    listing: None,
                });
                // During a lifecycle change, the two replies can describe
                // different moments. A configured status owns the row.
                if row.status == PluginStatus::Running {
                    row.contribution = Some(entry.contribution);
                }
            }
        })
        .err();
    Inventory {
        plugins: rows.into_values().collect(),
        installations_error,
        catalog_error,
    }
}

/// Request enable or disable for the exact selected host generation and
/// configured plugin ID. The daemon supplies the post-operation state.
///
/// # Errors
/// The operation can be refused, interrupted, or answered with an invalid or
/// mismatched response. The caller must reread state after an unknown outcome.
pub async fn set_enablement(
    client: &PaseoClient,
    generation: PaseoGeneration,
    plugin: &PluginId,
    desired: Enablement,
) -> Result<Enablement, PluginError> {
    let (request, response) = match desired {
        Enablement::Enabled => ("plugin.enable.request", "plugin.enable.response"),
        Enablement::Disabled => ("plugin.disable.request", "plugin.disable.response"),
    };
    let reply = client
        .request_on(
            generation,
            json!({ "type": request, "pluginId": plugin.as_str() }),
            response,
        )
        .await?;
    wire::enablement_reply(plugin, reply)
}

/// Read the retained log tail for one plugin, including daemon-published
/// built-ins. Scope the call to the generation that displayed the plugin.
///
/// # Errors
/// The transport can refuse the read, or the daemon can return an invalid or
/// mismatched response.
pub async fn logs(
    client: &PaseoClient,
    generation: PaseoGeneration,
    plugin: &PluginId,
) -> Result<Vec<LogEntry>, PluginError> {
    let response = client
        .request_on(
            generation,
            json!({ "type": "plugin.logs.get.request", "pluginId": plugin.as_str() }),
            "plugin.logs.get.response",
        )
        .await?;
    let logs: WireLogs = payload(response)?;
    if &logs.plugin_id != plugin {
        return Err(PluginError::WrongPlugin);
    }
    Ok(logs.entries)
}

#[cfg(test)]
mod tests;
