//! The selected v1 daemon owns registry access, artifact selection and
//! installation. Only typed listing metadata reaches the native gallery.

use std::{fmt, time::Duration};

use serde::Deserialize;
use serde_json::json;
use vessel_proto::plugins::PluginStatus;

use super::super::transport::{
    PaseoClient, PaseoConnection, PaseoError, PaseoFeatures, PaseoGeneration,
};
use super::{
    Enablement, PluginError, PluginId,
    wire::{InstalledPlugin, payload},
};

const REGISTRY_WAIT: Duration = Duration::from_secs(60);
const INSTALL_WAIT: Duration = Duration::from_secs(300);

/// A registry's exact `owner/slug` reference. Do not substitute the repository
/// URL because a registry ID makes the daemon select the reviewed artifact.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(try_from = "String")]
pub struct ListingId(String);

impl ListingId {
    /// Exact reference accepted by the selected daemon.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for ListingId {
    type Error = &'static str;

    fn try_from(id: String) -> Result<Self, Self::Error> {
        fn valid(section: &str) -> bool {
            section.split('-').all(|word| {
                !word.is_empty()
                    && word
                        .bytes()
                        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
            })
        }
        if id
            .split_once('/')
            .is_some_and(|(owner, name)| valid(owner) && valid(name))
        {
            return Ok(Self(id));
        }
        Err("invalid plugin registry ID")
    }
}

/// A reviewed registry entry returned by the daemon.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Listing {
    /// Stable identity including the registry owner.
    pub id: ListingId,
    /// Reviewed display name.
    pub name: String,
    /// Reviewed summary.
    pub description: String,
    /// Listing author metadata.
    pub author: ListingAuthor,
    /// When the registry reviewed the listing.
    pub reviewed_at: String,
}

/// Display metadata from the registry, independent of local installation ID.
#[derive(Clone, Debug, Deserialize)]
pub struct ListingAuthor {
    /// Registry author's chosen display name.
    pub name: Option<String>,
    /// GitHub account named by the registry.
    pub github: String,
}

/// Registry detail, with the published overview kept as inert text.
#[derive(Debug, Deserialize)]
pub struct ListingDetail {
    /// The reviewed metadata for this exact ID.
    #[serde(flatten)]
    pub listing: Listing,
    /// Plain overview from the selected daemon's registry.
    pub readme: String,
}

/// A path on the selected daemon. Forward it unchanged after checking that
/// it cannot be interpreted relative to the daemon's working directory.
#[derive(Clone)]
pub struct DirectorySource(String);

impl DirectorySource {
    /// Accept a Unix or Windows absolute path without control characters.
    ///
    /// # Errors
    /// Rejects an empty, relative, or control-containing path.
    pub fn new(path: &str) -> Result<Self, PluginError> {
        let local = path.starts_with('/') || path.starts_with(r"\\");
        let drive = matches!(path.as_bytes(), [letter, b':', b'/' | b'\\', ..] if letter.is_ascii_alphabetic());
        if (local || drive) && !path.chars().any(char::is_control) {
            return Ok(Self(path.to_owned()));
        }
        Err(PluginError::InvalidSource)
    }

    /// Borrow the path for display or the daemon request.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for DirectorySource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DirectorySource").finish_non_exhaustive()
    }
}

/// The real runtime installation ID and status returned after a write.
#[derive(Debug)]
pub struct Installation {
    /// Use this daemon-issued ID to open the new installation.
    pub id: PluginId,
    /// Initial status; the inventory will read it again.
    pub status: PluginStatus,
}

#[derive(Deserialize)]
struct Index {
    plugins: Vec<Listing>,
}
#[derive(Deserialize)]
struct Registry {
    index: Index,
}
#[derive(Deserialize)]
struct Detail {
    plugin: ListingDetail,
}
#[derive(Deserialize)]
struct Inspect {
    id: PluginId,
}
#[derive(Deserialize)]
struct Changed {
    plugin: InstalledPlugin,
}
#[derive(Deserialize)]
struct HostDocument {
    config: HostConfig,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct HostConfig {
    #[serde(default)]
    plugins_enabled: bool,
}

/// Return only advertised features from the originally selected generation.
///
/// # Errors
/// Refuses a stale or disconnected generation before using its capabilities.
pub fn advertised(
    client: &PaseoClient,
    generation: PaseoGeneration,
) -> Result<PaseoFeatures, PluginError> {
    match &*client.connection().borrow() {
        PaseoConnection::Connected {
            generation: actual,
            server,
        } if *actual == generation => Ok(server.features),
        PaseoConnection::Connected { .. }
        | PaseoConnection::Connecting
        | PaseoConnection::Disconnected { .. } => Err(PaseoError::StaleGeneration.into()),
    }
}

/// Read reviewed gallery listings through the selected host.
///
/// # Errors
/// The daemon lacks registry support, refuses access, or cannot return its index.
pub async fn listings(
    client: &PaseoClient,
    generation: PaseoGeneration,
) -> Result<Vec<Listing>, PluginError> {
    if !advertised(client, generation)?.plugin_registry {
        return Err(PluginError::UnsupportedContribution);
    }
    let reply = client
        .request_on_with_timeout(
            generation,
            json!({ "type": "plugin.registry.list.request" }),
            "plugin.registry.list.response",
            REGISTRY_WAIT,
        )
        .await?;
    let rows: Registry = payload(reply)?;
    Ok(rows.index.plugins)
}

/// Read the overview of exactly the reviewed entry the user chose.
///
/// # Errors
/// Returns a refusal, an unsupported feature, or a mismatched reply.
pub async fn listing(
    client: &PaseoClient,
    generation: PaseoGeneration,
    id: &ListingId,
) -> Result<ListingDetail, PluginError> {
    if !advertised(client, generation)?.plugin_registry {
        return Err(PluginError::UnsupportedContribution);
    }
    let reply = client
        .request_on_with_timeout(
            generation,
            json!({ "type": "plugin.registry.get.request", "id": id.as_str() }),
            "plugin.registry.get.response",
            REGISTRY_WAIT,
        )
        .await?;
    let detail: Detail = payload(reply)?;
    if &detail.plugin.listing.id != id {
        return Err(PluginError::WrongPlugin);
    }
    Ok(detail.plugin)
}

/// Read a trusted host directory's manifest ID before asking to install.
///
/// # Errors
/// The selected daemon cannot inspect or authorize the directory.
pub async fn inspect(
    client: &PaseoClient,
    generation: PaseoGeneration,
    path: &DirectorySource,
) -> Result<PluginId, PluginError> {
    let reply = client
        .request_on(
            generation,
            json!({ "type": "plugin.directory.inspect.request", "path": path.as_str() }),
            "plugin.directory.inspect.response",
        )
        .await?;
    Ok(payload::<Inspect>(reply)?.id)
}

/// The installation source a user explicitly confirmed on one host.
#[derive(Clone, Debug)]
pub enum InstallSource {
    /// Let the daemon install the reviewed registry artifact by ID.
    Registry(ListingId),
    /// Use the exact directory and manifest ID the user inspected.
    Directory(DirectorySource, PluginId),
}

/// Apply a user-confirmed install. The daemon owns downloading, verifying,
/// building and running the plugin. Never replay a timed-out installation.
///
/// # Errors
/// Returns a definite refusal or an uncertain transport outcome. Reread the
/// inventory before retrying an outcome-unknown operation.
pub async fn install(
    client: &PaseoClient,
    generation: PaseoGeneration,
    source: &InstallSource,
) -> Result<Installation, PluginError> {
    let (message, response) = match source {
        InstallSource::Registry(id) => {
            if !advertised(client, generation)?.plugin_source_installation {
                return Err(PluginError::UnsupportedContribution);
            }
            (
                json!({ "type": "plugin.source.install.request", "source": id.as_str() }),
                "plugin.source.install.response",
            )
        }
        InstallSource::Directory(path, id) => (
            json!({ "type": "plugin.directory.install.request", "path": path.as_str(), "id": id.as_str() }),
            "plugin.directory.install.response",
        ),
    };
    let reply = client
        .request_on_with_timeout(generation, message, response, INSTALL_WAIT)
        .await?;
    let actual = payload::<Changed>(reply)?.plugin;
    match source {
        InstallSource::Registry(listing) if actual.listing.as_ref() != Some(listing) => {
            return Err(PluginError::WrongPlugin);
        }
        InstallSource::Directory(_, expected) if &actual.id != expected => {
            return Err(PluginError::WrongPlugin);
        }
        InstallSource::Registry(_) | InstallSource::Directory(_, _) => {}
    }
    Ok(Installation {
        id: actual.id,
        status: actual.status,
    })
}

/// Read the selected host's global plugin switch without retaining its other
/// configuration fields. Absent is off, per the v1 daemon.
///
/// # Errors
/// Returns transport or decoding errors for this host generation.
pub async fn host_switch(
    client: &PaseoClient,
    generation: PaseoGeneration,
) -> Result<Enablement, PluginError> {
    let reply = client
        .request_on(
            generation,
            json!({ "type": "get_daemon_config_request" }),
            "get_daemon_config_response",
        )
        .await?;
    Ok(payload::<HostDocument>(reply)?
        .config
        .plugins_enabled
        .into())
}

/// Activate the host switch after the user explicitly confirmed trusting all
/// enabled installations. The v1 daemon applies this switch live.
///
/// # Errors
/// Returns refusal or a missing confirmation, without retrying the update.
pub async fn enable_host(
    client: &PaseoClient,
    generation: PaseoGeneration,
) -> Result<(), PluginError> {
    let reply = client
        .request_on(
            generation,
            json!({ "type": "set_daemon_config_request", "config": { "pluginsEnabled": true } }),
            "set_daemon_config_response",
        )
        .await?;
    if !payload::<HostDocument>(reply)?.config.plugins_enabled {
        return Err(PluginError::Unconfirmed);
    }
    Ok(())
}

/// Reload an existing exact installation using the daemon's plugin lifecycle,
/// without restarting the host service.
///
/// # Errors
/// The daemon may refuse, lose the request, or return a mismatched row.
pub async fn reload(
    client: &PaseoClient,
    generation: PaseoGeneration,
    id: &PluginId,
) -> Result<PluginStatus, PluginError> {
    let reply = client
        .request_on_with_timeout(
            generation,
            json!({ "type": "plugin.reload.request", "pluginId": id.as_str() }),
            "plugin.reload.response",
            INSTALL_WAIT,
        )
        .await?;
    let plugin = payload::<Changed>(reply)?.plugin;
    if &plugin.id != id {
        return Err(PluginError::WrongPlugin);
    }
    Ok(plugin.status)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn listing_ids_cannot_be_reinterpreted_as_unreviewed_source_addresses() {
        assert!(ListingId::try_from("team/example-plugin".to_owned()).is_ok());
        for invalid in [
            "../example",
            "npm:team/example",
            "example.test/team/plugin",
            "team//example",
        ] {
            assert!(ListingId::try_from(invalid.to_owned()).is_err());
        }
    }

    #[test]
    fn host_directory_is_absolute_and_preserves_the_exact_path() {
        assert_eq!(
            DirectorySource::new("/examples/Plugin folder ")
                .ok()
                .as_ref()
                .map(DirectorySource::as_str),
            Some("/examples/Plugin folder ")
        );
        assert!(DirectorySource::new(r"C:\examples\Plugin folder").is_ok());
        assert!(DirectorySource::new("../example").is_err());
        assert!(DirectorySource::new("/example\npath").is_err());
    }
}
