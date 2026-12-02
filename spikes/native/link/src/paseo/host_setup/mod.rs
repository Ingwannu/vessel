//! Register trusted destinations and obtain device invitations through the
//! authenticated Vessel 1.0 daemon. The manager still owns its host registry.

mod offer;
mod subscription;
mod target;
#[cfg(test)]
mod tests;

use std::{fmt, sync::Arc};

use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json};
use tokio::runtime::Handle;

use super::projects::HostDirectory;
use super::transport::{PaseoClient, PaseoConnection, PaseoError, PaseoGeneration, PaseoServer};
use subscription::Events;

pub use offer::RelayIdentity;
pub use target::{ConnectionKind, ConnectionReview, HostConnection};

/// Registry metadata that native host selection uses to check a relay offer's ID.
pub const EXPECTED_SERVER_ID: &str = "vessel.gpui.expected_server_id";
/// Fixed public documentation URL. Offer text is never sent to the opener.
pub const RELAY_SECURITY_DOCS: &str = "https://paseo.sh/docs/security";

/// Host setup errors keep credential-bearing input and daemon text out of diagnostics.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum SetupError {
    /// Invalid or unsupported connection text.
    #[error("Enter a supported host connection or a valid Paseo V2 pairing link")]
    InvalidConnection,
    /// A network WebSocket must validate TLS. Existing registrations are unaffected.
    #[error("Use wss://, tcp:// with ssl=true, SSH, or a pairing link for a nonloopback host")]
    TlsRequired,
    /// Label cannot be safely represented by the registry.
    #[error("Use a host label of at most 256 characters without line breaks")]
    InvalidLabel,
    /// Host connection was lost, refused or changed generation.
    #[error(transparent)]
    Transport(#[from] PaseoError),
    /// The daemon's response did not match the protocol.
    #[error("The host returned an invalid setup response")]
    Protocol,
    /// Selected host needs a daemon update to support this pairing action.
    #[error("Update this host to use device pairing or live relay configuration")]
    UpdateRequired,
    /// A relay was not configured or was disabled while the offer was requested.
    #[error("The selected host's relay is disabled")]
    RelayDisabled,
    /// Relay configuration requires an endpoint of the user's own.
    #[error("Configure a relay endpoint on this host before enabling the relay")]
    RelayEndpointRequired,
}

/// One reviewed registration. A repeated submission of this same intent uses
/// the same daemon source key, including after a lost reply.
#[derive(Debug)]
pub struct RegistrationIntent {
    connection: HostConnection,
    label: Option<String>,
    key: uuid::Uuid,
}

impl RegistrationIntent {
    /// Build a registration from the already masked connection editor.
    ///
    /// # Errors
    /// Invalid connections and unsafe labels fail before any network request.
    pub fn new(connection: String, label: &str) -> Result<Self, SetupError> {
        let label = label.trim();
        if label.encode_utf16().count() > 256 || label.chars().any(char::is_control) {
            return Err(SetupError::InvalidLabel);
        }
        Ok(Self {
            connection: HostConnection::parse(connection)?,
            label: (!label.is_empty()).then(|| label.to_owned()),
            key: uuid::Uuid::new_v4(),
        })
    }

    /// Safe facts to confirm before the managing daemon performs the dial.
    #[must_use]
    pub const fn review(&self) -> &ConnectionReview {
        self.connection.review()
    }
}

/// An acknowledged registration is keyed separately from the remote server ID.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RegisteredHost {
    /// Manager-assigned registration ID, available before the remote is online.
    pub registration_id: String,
}

#[derive(Deserialize)]
struct RegistrationReceipt {
    host: RegisteredHost,
}

/// Register through the authenticated manager for the same generation as the review.
///
/// # Errors
/// Refusal, timeout and generation changes are reported without remote error text.
pub async fn register(
    manager: &PaseoClient,
    generation: PaseoGeneration,
    intent: &RegistrationIntent,
) -> Result<RegisteredHost, SetupError> {
    let mut input = serde_json::Map::new();
    drop(input.insert("connection".to_owned(), json!(intent.connection.wire())));
    drop(input.insert("sourceKey".to_owned(), json!(intent.key.to_string())));
    if let Some(label) = &intent.label {
        drop(input.insert("label".to_owned(), json!(label)));
    }
    if let Some(relay) = &intent.review().relay {
        drop(input.insert(
            "metadata".to_owned(),
            json!({(EXPECTED_SERVER_ID): relay.server_id}),
        ));
    }
    let response = manager
        .request_on(
            generation,
            json!({"type": "hosts.add.request", "input": input}),
            "hosts.add.response",
        )
        .await?;
    Ok(payload::<RegistrationReceipt>(&response)?.host)
}

/// A manager's ordered host directory observation on one generation.
#[derive(Debug)]
pub struct HostWatch(Events);

impl HostWatch {
    /// Open observation before the first snapshot so a rapid registration
    /// status transition cannot land in the gap between list and subscribe.
    ///
    /// # Errors
    /// Returns a typed refusal or a malformed directory/observation response.
    pub async fn open(
        client: PaseoClient,
        runtime: Handle,
        generation: PaseoGeneration,
    ) -> Result<(HostDirectory, Self), SetupError> {
        let (response, events) = Events::open(
            client,
            runtime,
            generation,
            json!({"type": "hosts.list.request", "observe": true}),
            "hosts.list.response",
        )
        .await?;
        Ok((payload::<Directory>(&response)?.directory, Self(events)))
    }

    /// Wait for the next directory snapshot reported by this subscription.
    ///
    /// # Errors
    /// Lag requires a new subscription and initial snapshot.
    pub async fn next(&mut self) -> Result<HostDirectory, SetupError> {
        loop {
            let message = self.0.next().await?;
            if message.get("type").and_then(Value::as_str) == Some("hosts.changed")
                && self.0.owns(
                    message
                        .pointer("/payload/subscriptionId")
                        .and_then(Value::as_str),
                )
            {
                return Ok(payload::<Directory>(&message)?.directory);
            }
        }
    }
}

#[derive(Deserialize)]
struct Directory {
    directory: HostDirectory,
}

/// The current pairing state reported by the selected host.
#[derive(Debug)]
pub enum PairingState {
    /// An active invitation for this authenticated host.
    Offer(DeviceOffer),
    /// Withheld until the user explicitly enables the host's configured relay.
    Consent,
    /// A user-owned relay endpoint must be configured first.
    NeedsEndpoint,
    /// The host cannot take config changes over this API.
    UpdateRequired,
    /// Relay is active but the daemon supplied no usable invitation.
    Unavailable,
}

/// A validated offer used only for temporary QR encoding and explicit copying.
pub struct DeviceOffer(String);

impl fmt::Debug for DeviceOffer {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("DeviceOffer([redacted])")
    }
}

impl DeviceOffer {
    /// Use for QR encoding or an explicit clipboard action.
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PairingPayload {
    relay_enabled: bool,
    relay_endpoint_required: Option<bool>,
    url: String,
}

fn connected_server(
    client: &PaseoClient,
    generation: PaseoGeneration,
) -> Result<Arc<PaseoServer>, SetupError> {
    match &*client.connection().borrow() {
        PaseoConnection::Connected {
            generation: current,
            server,
        } if *current == generation => Ok(Arc::clone(server)),
        PaseoConnection::Connected { .. }
        | PaseoConnection::Connecting
        | PaseoConnection::Disconnected { .. } => Err(PaseoError::StaleGeneration.into()),
    }
}

/// Read the selected, authenticated daemon's own pairing offer.
///
/// # Errors
/// A different identity, stale transport, unsupported host or malformed offer is refused.
pub async fn read_pairing(
    client: &PaseoClient,
    generation: PaseoGeneration,
) -> Result<PairingState, SetupError> {
    let server = connected_server(client, generation)?;
    if !server.features.daemon_status_rpc {
        return Ok(PairingState::UpdateRequired);
    }
    let response = client
        .request_on(
            generation,
            json!({"type": "daemon.get_pairing_offer.request"}),
            "daemon.get_pairing_offer.response",
        )
        .await?;
    let offer: PairingPayload = payload(&response)?;
    if !offer.relay_enabled {
        return Ok(if offer.relay_endpoint_required == Some(true) {
            PairingState::NeedsEndpoint
        } else if server.features.relay_config {
            PairingState::Consent
        } else {
            PairingState::UpdateRequired
        });
    }
    if offer.url.is_empty() {
        return Ok(PairingState::Unavailable);
    }
    // The issuing RPC returns its public-key invitation fragment, never a
    // password-bearing relay connection URI. Only that shape reaches QR/copy.
    if !offer.url.contains("#offer=") {
        return Err(SetupError::Protocol);
    }
    let identity = offer::parse(&offer.url)
        .map_err(|_source| SetupError::Protocol)?
        .ok_or(SetupError::Protocol)?;
    if identity.server_id != server.server_id {
        return Err(PaseoError::IdentityMismatch.into());
    }
    drop(connected_server(client, generation)?);
    Ok(PairingState::Offer(DeviceOffer(offer.url)))
}

/// Apply the user's explicit relay consent to the selected host, then read its offer.
///
/// # Errors
/// Rejects unsupported hosts, missing endpoint or a concurrent config/generation change.
pub async fn enable_relay(
    client: &PaseoClient,
    generation: PaseoGeneration,
) -> Result<PairingState, SetupError> {
    let server = connected_server(client, generation)?;
    if !server.features.daemon_status_rpc || !server.features.relay_config {
        return Err(SetupError::UpdateRequired);
    }
    match read_pairing(client, generation).await? {
        PairingState::Consent => {}
        PairingState::NeedsEndpoint => return Err(SetupError::RelayEndpointRequired),
        other @ (PairingState::Offer(_)
        | PairingState::UpdateRequired
        | PairingState::Unavailable) => return Ok(other),
    }
    drop(client
        .request_on(
            generation,
            json!({"type": "set_daemon_config_request", "config": {"relay": {"enabled": true}}}),
            "set_daemon_config_response",
        )
        .await?);
    match read_pairing(client, generation).await? {
        PairingState::Consent => Err(SetupError::RelayDisabled),
        other @ (PairingState::NeedsEndpoint
        | PairingState::Offer(_)
        | PairingState::UpdateRequired
        | PairingState::Unavailable) => Ok(other),
    }
}

/// Selected host configuration changes for refreshing a visible invitation.
#[derive(Debug)]
pub struct PairingWatch(Events);

impl PairingWatch {
    /// Attach to the existing explicit config status category.
    ///
    /// # Errors
    /// Reports a closed generation or rejected subscription.
    pub async fn open(
        client: PaseoClient,
        runtime: Handle,
        generation: PaseoGeneration,
    ) -> Result<Self, SetupError> {
        let (_, events) = Events::open(client, runtime, generation,
            json!({"type": "session.events.set_subscription.request", "events": ["status.daemon_config_changed"]}),
            "session.events.set_subscription.response").await?;
        Ok(Self(events))
    }

    /// Wait for the next invalidation. Read the offer again after this arrives.
    ///
    /// # Errors
    /// A lagged observer must revalidate the current offer.
    pub async fn changed(&mut self) -> Result<(), SetupError> {
        loop {
            let message = self.0.next().await?;
            if message.get("type").and_then(Value::as_str) == Some("status")
                && message.pointer("/payload/status").and_then(Value::as_str)
                    == Some("daemon_config_changed")
            {
                return Ok(());
            }
        }
    }
}

fn payload<T: DeserializeOwned>(response: &Value) -> Result<T, SetupError> {
    let payload = response.get("payload").ok_or(SetupError::Protocol)?;
    T::deserialize(payload).map_err(|_source| SetupError::Protocol)
}
