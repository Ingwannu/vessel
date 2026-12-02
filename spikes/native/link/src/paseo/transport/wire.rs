//! The physical WebSocket and the small Paseo envelope it carries.

use std::sync::Arc;

use bytes::Bytes;
use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize, Serializer};
use serde_json::Value;
use tokio::net::TcpStream;
use tokio_tungstenite::tungstenite::Error as WebSocketError;
use tokio_tungstenite::tungstenite::protocol::{Message, WebSocketConfig};
use tokio_tungstenite::{
    Connector, MaybeTlsStream, WebSocketStream, connect_async_tls_with_config,
};
use url::Url;

use super::config::Credential;
use super::{PaseoError, PaseoServer};

type Socket = WebSocketStream<MaybeTlsStream<TcpStream>>;
const PROTOCOL_VERSION: u16 = 1;
pub(super) const MAX_MESSAGE_BYTES: usize = 100 * 1024 * 1024;

pub(super) enum Frame {
    Text(String),
    Binary(Bytes),
}

impl Frame {
    pub(super) fn len(&self) -> usize {
        match self {
            Self::Text(text) => text.len(),
            Self::Binary(bytes) => bytes.len(),
        }
    }

    pub(super) fn check_size(&self, limit: usize) -> Result<(), PaseoError> {
        if self.len() > limit {
            Err(PaseoError::FrameTooLarge)
        } else {
            Ok(())
        }
    }
}

pub(super) struct Physical(Socket);

impl Physical {
    pub(super) async fn connect(url: &Url) -> Result<Self, PaseoError> {
        let config = WebSocketConfig::default()
            .max_frame_size(Some(MAX_MESSAGE_BYTES))
            .max_message_size(Some(MAX_MESSAGE_BYTES));
        // This dialer does not follow redirects. Any external host must have
        // passed the TLS/pinned identity policy in PaseoConfig before hello.
        let tls = if url.scheme() == "wss" {
            Some(
                tokio::task::spawn_blocking(tls_connector)
                    .await
                    .map_err(|_redacted| PaseoError::ConnectFailed)??,
            )
        } else {
            None
        };
        let (socket, _) = connect_async_tls_with_config(url.as_str(), Some(config), true, tls)
            .await
            .map_err(|error| {
                if matches!(error, WebSocketError::Http(response) if response.status().as_u16() == 401) {
                    PaseoError::PasswordRequired
                } else {
                    PaseoError::ConnectFailed
                }
            })?;
        Ok(Self(socket))
    }

    pub(super) async fn send(&mut self, frame: Frame) -> Result<(), PaseoError> {
        let message = match frame {
            Frame::Text(text) => Message::Text(text.into()),
            Frame::Binary(bytes) => Message::Binary(bytes),
        };
        self.0
            .send(message)
            .await
            .map_err(|_redacted| PaseoError::Disconnected)
    }

    pub(super) async fn receive(&mut self) -> Result<Frame, PaseoError> {
        loop {
            let message = self.0.next().await.ok_or(PaseoError::Disconnected)?;
            match message.map_err(|error| {
                if matches!(error, WebSocketError::Capacity(_)) {
                    PaseoError::FrameTooLarge
                } else {
                    PaseoError::Disconnected
                }
            })? {
                Message::Text(text) => return Ok(Frame::Text(text.as_str().to_owned())),
                Message::Binary(bytes) => return Ok(Frame::Binary(bytes)),
                Message::Close(close) => {
                    let error = close.map_or(PaseoError::Disconnected, |close| {
                        match u16::from(close.code) {
                            1009 => PaseoError::FrameTooLarge,
                            4003 => PaseoError::IncompatibleProtocol,
                            4401 if close.reason.as_str() == "Password required" => {
                                PaseoError::PasswordRequired
                            }
                            4401 => PaseoError::CredentialRejected,
                            _ => PaseoError::Disconnected,
                        }
                    });
                    return Err(error);
                }
                // Tungstenite already queues the matching pong. Keep every
                // receive poll cancellation-safe by leaving the flush in the socket.
                Message::Ping(_) | Message::Pong(_) => {}
                Message::Frame(_) => return Err(PaseoError::Protocol),
            }
        }
    }
}

fn tls_connector() -> Result<Connector, PaseoError> {
    let mut roots = rustls::RootCertStore::empty();
    let _counts = roots.add_parsable_certificates(rustls_native_certs::load_native_certs().certs);
    if roots.is_empty() {
        return Err(PaseoError::ConnectFailed);
    }
    // ADR 0005: selecting ring locally avoids a panic or process-wide provider change.
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let config = rustls::ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .map_err(|_redacted| PaseoError::ConnectFailed)?
        .with_root_certificates(roots)
        .with_no_client_auth();
    Ok(Connector::Rustls(Arc::new(config)))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Hello<'a> {
    #[serde(rename = "type")]
    kind: &'static str,
    client_id: &'a str,
    client_type: &'static str,
    protocol_version: u16,
    capabilities: Capabilities,
    #[serde(skip_serializing_if = "Option::is_none")]
    auth: Option<Credential>,
}

// These are implemented by the native domain callers. Omit binary chunking
// and compact/specialized formats whose TS codecs are separate features.
struct Capabilities;

impl Serialize for Capabilities {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let supported = [
            "hello_rejection",
            "terminal_chunked_replay",
            "owned_subscriptions",
            "explicit_event_subscriptions",
            "all_providers",
        ];
        serializer.collect_map(supported.map(|name| (name, true)))
    }
}

pub(super) fn hello(client_id: &str, auth: Option<Credential>) -> Result<Frame, PaseoError> {
    to_frame(&Hello {
        kind: "hello",
        client_id,
        client_type: "cli",
        protocol_version: PROTOCOL_VERSION,
        capabilities: Capabilities,
        auth,
    })
}

#[derive(Serialize)]
struct Session<T> {
    #[serde(rename = "type")]
    kind: &'static str,
    message: T,
}

pub(super) fn session_frame(message: Value) -> Result<Frame, PaseoError> {
    let _kind = message_type(&message)?;
    to_frame(&Session {
        kind: "session",
        message,
    })
}

fn to_frame(value: &impl Serialize) -> Result<Frame, PaseoError> {
    serde_json::to_string(value)
        .map(Frame::Text)
        .map_err(|_redacted| PaseoError::Protocol)
}

pub(super) fn ping() -> Frame {
    Frame::Text(r#"{"type":"ping"}"#.to_owned())
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub(super) enum Envelope {
    Session {
        message: Value,
    },
    #[serde(rename = "hello.rejected")]
    HelloRejected {
        reason: Rejection,
    },
    Pong,
    #[serde(other)]
    Unknown,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Rejection {
    PasswordRequired,
    IncorrectPassword,
    IncompatibleProtocol,
    #[serde(other)]
    Unknown,
}

impl From<Rejection> for PaseoError {
    fn from(reason: Rejection) -> Self {
        match reason {
            Rejection::PasswordRequired => Self::PasswordRequired,
            Rejection::IncorrectPassword => Self::CredentialRejected,
            Rejection::IncompatibleProtocol => Self::IncompatibleProtocol,
            Rejection::Unknown => Self::Protocol,
        }
    }
}

pub(super) fn envelope(text: &str) -> Result<Envelope, PaseoError> {
    serde_json::from_str(text).map_err(|_redacted| PaseoError::Protocol)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ServerInfo {
    protocol_version: u16,
    #[serde(flatten)]
    server: PaseoServer,
}

pub(super) fn server_info(message: &Value) -> Result<Option<PaseoServer>, PaseoError> {
    if message_type(message)? != "status" {
        return Ok(None);
    }
    let Some(payload) = message.get("payload") else {
        return Err(PaseoError::Protocol);
    };
    if payload.get("status").and_then(Value::as_str) != Some("server_info") {
        return Ok(None);
    }
    let info = ServerInfo::deserialize(payload).map_err(|_redacted| PaseoError::Protocol)?;
    if info.protocol_version != PROTOCOL_VERSION {
        return Err(PaseoError::IncompatibleProtocol);
    }
    drop(
        super::config::server_id(&info.server.server_id)
            .map_err(|_redacted| PaseoError::Protocol)?,
    );
    if info.server.hostname.is_empty() || info.server.version.is_empty() {
        return Err(PaseoError::Protocol);
    }
    Ok(Some(info.server))
}

pub(super) fn message_type(message: &Value) -> Result<&str, PaseoError> {
    message
        .get("type")
        .and_then(Value::as_str)
        .filter(|kind| !kind.is_empty())
        .ok_or(PaseoError::Protocol)
}

pub(super) fn request_id(message: &Value) -> Result<Option<&str>, PaseoError> {
    let top = message.get("requestId").and_then(Value::as_str);
    let nested = message
        .get("payload")
        .and_then(|payload| payload.get("requestId"))
        .and_then(Value::as_str);
    if let (Some(first), Some(second)) = (top, nested)
        && first != second
    {
        return Err(PaseoError::Protocol);
    }
    Ok(top.or(nested))
}

pub(super) fn refusal(message: &Value) -> PaseoError {
    let payload = message.get("payload");
    let code = payload
        .and_then(|value| value.get("code"))
        .and_then(Value::as_str);
    if code == Some("handler_error")
        && let Some(payload) = payload
        && payload.get("requestType").and_then(Value::as_str) == Some("set_daemon_config_request")
        && let Some(error) = payload.get("error").and_then(Value::as_str)
    {
        // These pinned daemon classes retain an actionable reason without
        // copying arbitrary peer text (which may include a credential).
        if error.starts_with("Request failed: Relay is controlled by a daemon launch override") {
            return PaseoError::RelayLaunchOverride;
        }
        if error.starts_with("Request failed: Invalid host:port") {
            return PaseoError::RelayEndpointInvalid;
        }
    }
    match code {
        Some("access_denied" | "permission_denied" | "forbidden") => PaseoError::PermissionDenied,
        Some("host_offline" | "host_unknown" | "host_disabled") => PaseoError::HostOffline,
        Some("server_id_mismatch") => PaseoError::IdentityMismatch,
        Some("authentication_failed") => PaseoError::CredentialRejected,
        _ => PaseoError::Refused,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{
        Credential, Envelope, Frame, PaseoError, envelope, hello, request_id, server_info,
    };

    #[test]
    fn local_hello_matches_pinned_protocol() {
        let token = "fixture-token";
        let parsed = hello(
            "native-fixture",
            Some(Credential::LocalCredential {
                token: token.to_owned(),
            }),
        )
        .and_then(|frame| match frame {
            Frame::Text(text) => serde_json::from_str::<serde_json::Value>(&text)
                .map_err(|_error| PaseoError::Protocol),
            Frame::Binary(_) => Err(PaseoError::Protocol),
        });
        assert_eq!(
            parsed,
            Ok(json!({
                "type": "hello",
                "clientId": "native-fixture",
                "clientType": "cli",
                "protocolVersion": 1,
                "auth": {"kind": "localCredential", "token": token},
                "capabilities": {
                    "hello_rejection": true,
                    "terminal_chunked_replay": true,
                    "owned_subscriptions": true,
                    "explicit_event_subscriptions": true,
                    "all_providers": true
                }
            }))
        );
    }

    #[test]
    fn hello_waits_for_typed_server_info() {
        let server = envelope(
            r#"{
          "type":"session", "message":{"type":"status", "payload":{
            "status":"server_info", "protocolVersion":1,
            "serverId":"srv_fixture", "hostname":"fixture", "version":"1.0.0",
            "features":{"usageSources":true,"fsEntryOps":true}}
          }}"#,
        )
        .and_then(|envelope| match envelope {
            Envelope::Session { message } => server_info(&message)?.ok_or(PaseoError::Protocol),
            Envelope::HelloRejected { .. } | Envelope::Pong | Envelope::Unknown => {
                Err(PaseoError::Protocol)
            }
        });
        assert!(matches!(server, Ok(server)
            if server.server_id == "srv_fixture"
                && server.features.usage_sources
                && server.features.fs_entry_ops
                && !server.features.usage_setting));
        assert!(matches!(
            server_info(&json!({"type": "unrelated"})),
            Ok(None)
        ));
    }

    #[test]
    fn identifies_top_level_nested_and_conflicting_request_ids() {
        assert_eq!(request_id(&json!({"requestId":"outer"})), Ok(Some("outer")));
        assert_eq!(
            request_id(&json!({"payload":{"requestId":"nested"}})),
            Ok(Some("nested"))
        );
        assert_eq!(
            request_id(&json!({"requestId":"outer", "payload":{"requestId":"nested"}})),
            Err(PaseoError::Protocol)
        );
    }
}
