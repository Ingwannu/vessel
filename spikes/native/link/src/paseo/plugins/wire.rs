//! The v1 JSON decoding edge. The shared transport carries complete session
//! envelopes as `Value`; this module only decodes a plugin reply's payload.

use std::fmt;

use serde::de::{DeserializeOwned, Error as _};
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use vessel_proto::plugins::PluginStatus;

use super::marketplace::ListingId;
use super::{Enablement, PluginError};

/// The v1 runtime installation key. The v1 schema has no length bound, so
/// the Rust node's bounded file-name type would reject valid v1 IDs.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(try_from = "String")]
pub struct PluginId(String);

impl PluginId {
    /// Borrow the v1 identifier for a request or label.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for PluginId {
    type Error = &'static str;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        let mut bytes = value.bytes();
        if bytes.next().is_some_and(|b| b.is_ascii_lowercase())
            && bytes.all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        {
            Ok(Self(value))
        } else {
            Err("invalid Paseo plugin id")
        }
    }
}

/// The catalog publishes JavaScript as a string. Its body is discarded
/// immediately and only availability crosses into GPUI.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ClientContribution {
    /// The daemon supplied a nonempty client bundle for the Electron runtime.
    Published,
    /// The daemon returned an empty client bundle for this live plugin.
    DaemonOnly,
    /// The field was absent, so the client cannot determine availability.
    #[default]
    Unspecified,
}

/// Output stream captured by the daemon's plugin runner.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LogStream {
    /// Standard output.
    Stdout,
    /// Standard error.
    Stderr,
}

/// A daemon plugin log line. Keep its contents out of tracing output.
#[derive(Deserialize)]
pub struct LogEntry {
    /// The daemon's RFC 3339 timestamp.
    pub timestamp: chrono::DateTime<chrono::Utc>,
    /// The subprocess output stream.
    pub stream: LogStream,
    /// Original text to draw in the selected plugin's log view.
    pub message: String,
}

impl fmt::Debug for LogEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LogEntry")
            .field("timestamp", &self.timestamp)
            .field("stream", &self.stream)
            .finish_non_exhaustive()
    }
}

#[derive(Deserialize)]
pub(super) struct Installed {
    pub(super) plugins: Vec<InstalledPlugin>,
}

#[derive(Deserialize)]
pub(super) struct InstalledPlugin {
    pub(super) id: PluginId,
    pub(super) name: Option<String>,
    pub(super) description: Option<String>,
    pub(super) enabled: bool,
    pub(super) status: PluginStatus,
    pub(super) error: Option<String>,
    #[serde(
        default,
        rename = "installation",
        deserialize_with = "listing_identity"
    )]
    pub(super) listing: Option<ListingId>,
}

fn listing_identity<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<ListingId>, D::Error> {
    #[derive(Deserialize)]
    struct Installed {
        identity: Identity,
    }
    #[derive(Deserialize)]
    struct Identity {
        registry: Option<Registry>,
    }
    #[derive(Deserialize)]
    struct Registry {
        id: ListingId,
    }
    Ok(Option::<Installed>::deserialize(deserializer)?
        .and_then(|item| item.identity.registry)
        .map(|registry| registry.id))
}

#[derive(Deserialize)]
pub(super) struct Catalog {
    pub(super) plugins: Vec<Publication>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Publication {
    pub(super) id: PluginId,
    #[serde(default, rename = "clientBundle", deserialize_with = "classify_bundle")]
    pub(super) contribution: ClientContribution,
}

fn classify_bundle<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<ClientContribution, D::Error> {
    String::deserialize(deserializer).map(|bundle| {
        if bundle.is_empty() {
            ClientContribution::DaemonOnly
        } else {
            ClientContribution::Published
        }
    })
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct WireLogs {
    pub(super) plugin_id: PluginId,
    pub(super) entries: Vec<LogEntry>,
}

pub(super) fn payload<T: DeserializeOwned>(mut response: Value) -> Result<T, PluginError> {
    let payload = response
        .as_object_mut()
        .and_then(|object| object.remove("payload"))
        .ok_or_else(|| {
            PluginError::Response(serde_json::Error::custom("missing plugin payload"))
        })?;
    serde_json::from_value(payload).map_err(PluginError::Response)
}

pub(super) fn enablement_reply(plugin: &PluginId, reply: Value) -> Result<Enablement, PluginError> {
    #[derive(Deserialize)]
    struct Action {
        plugin: InstalledPlugin,
    }
    let action: Action = payload(reply)?;
    if &action.plugin.id != plugin {
        return Err(PluginError::WrongPlugin);
    }
    Ok(action.plugin.enabled.into())
}
