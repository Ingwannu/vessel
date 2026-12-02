//! Validate and describe a registration before the user sends it to the manager.

use std::fmt;

use url::{Host, Url};

use super::SetupError;
use super::offer::{self, RelayIdentity};

const CONNECTION_BYTES: usize = 16 * 1024;

/// Transport chosen by the managing daemon for a registered destination.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConnectionKind {
    /// Unencrypted WebSocket confined to the manager's numeric loopback.
    Loopback,
    /// Direct WebSocket with TLS validated by the manager.
    Tls,
    /// Manager-owned OpenSSH connection and its host verification.
    Ssh,
    /// Paseo end-to-end relay using the public key from an invitation.
    Relay,
}

/// Credential-free facts to confirm before registration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConnectionReview {
    /// Safe connection family.
    pub kind: ConnectionKind,
    /// Authority and port, without any query, raw URI or credential.
    pub endpoint: String,
    /// Daemon identity and public-key fingerprint from a relay invitation.
    pub relay: Option<RelayIdentity>,
}

/// Uncommitted registration input. The raw value is exposed only at the RPC boundary.
pub struct HostConnection {
    raw: String,
    review: ConnectionReview,
}

impl fmt::Debug for HostConnection {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("HostConnection")
            .field("review", &self.review)
            .finish_non_exhaustive()
    }
}

impl HostConnection {
    /// Accept a supported manager-owned connection or V2 invitation.
    ///
    /// # Errors
    /// Rejects malformed input and direct nonloopback connections without TLS.
    pub fn parse(mut input: String) -> Result<Self, SetupError> {
        // Trim on UTF-8 boundaries without copying a credential-bearing input.
        input.truncate(input.trim_end().len());
        let prefix_bytes = input.len().saturating_sub(input.trim_start().len());
        if prefix_bytes != 0 {
            drop(input.drain(..prefix_bytes));
        }
        if input.is_empty() || input.len() > CONNECTION_BYTES || input.chars().any(char::is_control)
        {
            return Err(SetupError::InvalidConnection);
        }
        if let Some(relay) = offer::parse(&input)? {
            return Ok(Self {
                raw: input,
                review: ConnectionReview {
                    kind: ConnectionKind::Relay,
                    endpoint: relay.endpoint.clone(),
                    relay: Some(relay),
                },
            });
        }
        let (raw, review) = if input.starts_with("ssh://") {
            let review = ssh_review(&input)?;
            (input, review)
        } else {
            socket_review(&input)?
        };
        Ok(Self { raw, review })
    }

    /// Safe connection summary for the explicit confirmation UI.
    #[must_use]
    pub const fn review(&self) -> &ConnectionReview {
        &self.review
    }

    pub(super) fn wire(&self) -> &str {
        &self.raw
    }
}

fn ssh_review(value: &str) -> Result<ConnectionReview, SetupError> {
    let url = Url::parse(value).map_err(|_source| SetupError::InvalidConnection)?;
    let host = url
        .host_str()
        .filter(|host| safe_ssh_host(host))
        .ok_or(SetupError::InvalidConnection)?;
    if url.password().is_some()
        || !matches!(url.path(), "" | "/")
        || url.fragment().is_some()
        || (!url.username().is_empty() && !safe_ssh_host(url.username()))
        || url.port() == Some(0)
    {
        return Err(SetupError::InvalidConnection);
    }
    let daemon_port = option(&url, "daemonPort")?.map_or(Ok(7767), |port| positive_port(&port))?;
    let _password = option(&url, "password")?;
    if url
        .query_pairs()
        .any(|(key, _)| !matches!(key.as_ref(), "password" | "daemonPort"))
    {
        return Err(SetupError::InvalidConnection);
    }
    Ok(ConnectionReview {
        kind: ConnectionKind::Ssh,
        endpoint: format!(
            "{host}:{} · daemon port {daemon_port}",
            url.port().unwrap_or(22)
        ),
        relay: None,
    })
}

fn safe_ssh_host(host: &str) -> bool {
    !host.is_empty()
        && !host.starts_with('-')
        && host
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"_-.[]:".contains(&byte))
}

fn socket_review(value: &str) -> Result<(String, ConnectionReview), SetupError> {
    let mut url = if value.contains("://") {
        Url::parse(value)
    } else if value.bytes().all(|byte| byte.is_ascii_digit()) {
        Url::parse(&format!("tcp://127.0.0.1:{value}"))
    } else {
        validate_authority(value)?;
        Url::parse(&format!("tcp://{value}"))
    }
    .map_err(|_source| SetupError::InvalidConnection)?;
    let scheme = url.scheme();
    if !matches!(scheme, "tcp" | "ws" | "wss")
        || !url.username().is_empty()
        || url.password().is_some()
        || url.fragment().is_some()
        || url.port() == Some(0)
        || (scheme == "tcp" && url.port().is_none())
        || (scheme == "tcp" && !matches!(url.path(), "" | "/"))
        || (scheme != "tcp" && !matches!(url.path(), "/" | "/ws"))
    {
        return Err(SetupError::InvalidConnection);
    }
    let _password = option(&url, "password")?;
    let ssl = option(&url, "ssl")?;
    if url
        .query_pairs()
        .any(|(key, _)| key != "password" && !(scheme == "tcp" && key == "ssl"))
        || ssl
            .as_deref()
            .is_some_and(|value| !matches!(value, "true" | "false"))
    {
        return Err(SetupError::InvalidConnection);
    }
    let tls = scheme == "wss" || ssl.as_deref() == Some("true");
    if !tls {
        if url.host_str() == Some("localhost") {
            url.set_host(Some("127.0.0.1"))
                .map_err(|_source| SetupError::InvalidConnection)?;
        }
        if !is_loopback(&url) {
            return Err(SetupError::TlsRequired);
        }
    }
    let host = url.host_str().ok_or(SetupError::InvalidConnection)?;
    let port = url
        .port_or_known_default()
        .ok_or(SetupError::InvalidConnection)?;
    Ok((
        url.to_string(),
        ConnectionReview {
            kind: if tls {
                ConnectionKind::Tls
            } else {
                ConnectionKind::Loopback
            },
            endpoint: format!("{host}:{port}"),
            relay: None,
        },
    ))
}

fn is_loopback(url: &Url) -> bool {
    match url.host() {
        Some(Host::Ipv4(ip)) => ip.is_loopback(),
        Some(Host::Ipv6(ip)) => ip.is_loopback(),
        // url treats tcp:// as an opaque scheme and its IPv4 host as a domain.
        Some(Host::Domain(host)) => host
            .parse::<std::net::Ipv4Addr>()
            .is_ok_and(|ip| ip.is_loopback()),
        None => false,
    }
}

pub(super) fn positive_port(value: &str) -> Result<u16, SetupError> {
    value
        .parse::<u16>()
        .ok()
        .filter(|port| *port != 0)
        .ok_or(SetupError::InvalidConnection)
}

pub(super) fn option(url: &Url, name: &str) -> Result<Option<String>, SetupError> {
    let mut values = url.query_pairs().filter(|(key, _)| key == name);
    let first = values.next().map(|(_, value)| value.into_owned());
    if values.next().is_some() {
        return Err(SetupError::InvalidConnection);
    }
    Ok(first)
}

pub(super) fn validate_authority(authority: &str) -> Result<(), SetupError> {
    let (host, port) = authority
        .rsplit_once(':')
        .ok_or(SetupError::InvalidConnection)?;
    let _port = positive_port(port)?;
    if !safe_ssh_host(host) || (host.contains(':') && !host.starts_with('[')) {
        return Err(SetupError::InvalidConnection);
    }
    let url = Url::parse(&format!("https://{authority}/"))
        .map_err(|_source| SetupError::InvalidConnection)?;
    if url.host().is_none()
        || url.path() != "/"
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err(SetupError::InvalidConnection);
    }
    Ok(())
}
