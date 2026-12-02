//! Paseo V2 invitation decoding. The manager retains relay and E2EE ownership.

use std::fmt::Write as _;

use base64::{
    Engine as _,
    engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD},
};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use url::Url;

use super::SetupError;
use super::target::{option, validate_authority};

/// Identity a relay invitation asks the manager to reach.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RelayIdentity {
    /// Stable daemon identifier encoded in the invitation.
    pub server_id: String,
    /// SHA-256 fingerprint of the daemon's X25519 public key.
    pub fingerprint: String,
    /// Relay endpoint, without a password or the invitation fragment.
    pub endpoint: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct V2Offer {
    v: u8,
    server_id: String,
    daemon_public_key_b64: String,
    relay: RelayEndpoint,
    // Validate the negotiated floor while leaving the original offer intact for the manager.
    #[serde(rename = "minimumSecurityMode")]
    _minimum_security_mode: Option<Security>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RelayEndpoint {
    endpoint: String,
    #[serde(rename = "useTls")]
    _use_tls: Option<bool>,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Security {
    Protected,
}

pub(super) fn parse(value: &str) -> Result<Option<RelayIdentity>, SetupError> {
    if value.starts_with("relay://") {
        return parse_uri(value).map(Some);
    }
    let Some((prefix, fragment)) = value.split_once('#') else {
        return Ok(None);
    };
    if !fragment.starts_with("offer=") && !fragment.starts_with("connect=") {
        return Ok(None);
    }
    validate_wrapper(prefix)?;
    if let Some(encoded) = fragment.strip_prefix("offer=") {
        let json = URL_SAFE_NO_PAD
            .decode(encoded)
            .map_err(|_source| SetupError::InvalidConnection)?;
        let offer: V2Offer =
            serde_json::from_slice(&json).map_err(|_source| SetupError::InvalidConnection)?;
        if offer.v != 2 {
            return Err(SetupError::InvalidConnection);
        }
        return identity(
            &offer.server_id,
            &offer.daemon_public_key_b64,
            offer.relay.endpoint,
        )
        .map(Some);
    }
    let encoded = fragment
        .strip_prefix("connect=")
        .ok_or(SetupError::InvalidConnection)?;
    // The published wrapper uses encodeURIComponent. Reject alternate parsing
    // boundaries instead of letting query decoding reinterpret unescaped bytes.
    if encoded.contains(['+', '&', '=']) {
        return Err(SetupError::InvalidConnection);
    }
    let decoded = percent_decode(encoded)?;
    parse_uri(&decoded).map(Some)
}

fn validate_wrapper(prefix: &str) -> Result<(), SetupError> {
    if prefix.is_empty() {
        return Ok(());
    }
    let url = Url::parse(prefix).map_err(|_source| SetupError::InvalidConnection)?;
    if !matches!(url.scheme(), "https" | "http")
        || url.host().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
    {
        return Err(SetupError::InvalidConnection);
    }
    Ok(())
}

fn parse_uri(value: &str) -> Result<RelayIdentity, SetupError> {
    let url = Url::parse(value).map_err(|_source| SetupError::InvalidConnection)?;
    if url.scheme() != "relay"
        || !url.username().is_empty()
        || url.password().is_some()
        || url.fragment().is_some()
    {
        return Err(SetupError::InvalidConnection);
    }
    let host = url.host_str().ok_or(SetupError::InvalidConnection)?;
    let port = url.port().ok_or(SetupError::InvalidConnection)?;
    let endpoint = format!("{host}:{port}");
    let path = url
        .path()
        .strip_prefix('/')
        .ok_or(SetupError::InvalidConnection)?;
    let id = percent_decode(path)?;
    let public_key = option(&url, "key")?.ok_or(SetupError::InvalidConnection)?;
    let _password = option(&url, "password")?;
    let security = option(&url, "security")?;
    let ssl = option(&url, "ssl")?;
    if security.as_deref().is_some_and(|mode| mode != "protected")
        || ssl
            .as_deref()
            .is_some_and(|value| !matches!(value, "true" | "false"))
        || url
            .query_pairs()
            .any(|(key, _)| !matches!(key.as_ref(), "key" | "password" | "ssl" | "security"))
    {
        return Err(SetupError::InvalidConnection);
    }
    identity(&id, &public_key, endpoint)
}

fn percent_decode(encoded: &str) -> Result<String, SetupError> {
    if encoded.contains(['+', '&']) {
        return Err(SetupError::InvalidConnection);
    }
    let form = format!("v={encoded}");
    let (_, value) = url::form_urlencoded::parse(form.as_bytes())
        .next()
        .ok_or(SetupError::InvalidConnection)?;
    if value.contains('\u{fffd}') {
        return Err(SetupError::InvalidConnection);
    }
    Ok(value.into_owned())
}

fn identity(server_id: &str, key: &str, endpoint: String) -> Result<RelayIdentity, SetupError> {
    validate_authority(&endpoint)?;
    let server_id = super::super::transport::validated_server_id(server_id)?;
    if !server_id
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || b"_.-".contains(&byte))
    {
        return Err(SetupError::InvalidConnection);
    }
    let key = STANDARD
        .decode(key)
        .map_err(|_source| SetupError::InvalidConnection)?;
    if key.len() != 32 {
        return Err(SetupError::InvalidConnection);
    }
    let mut fingerprint = String::with_capacity(64);
    for byte in Sha256::digest(key) {
        write!(&mut fingerprint, "{byte:02x}").map_err(|_source| SetupError::Protocol)?;
    }
    Ok(RelayIdentity {
        server_id,
        fingerprint,
        endpoint,
    })
}
