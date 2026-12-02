//! Logical host routes use the managing daemon's existing authenticated socket.

use bytes::{Buf, BufMut, Bytes, BytesMut};
use serde::Deserialize;
use serde_json::{Value, json};
use tokio::sync::{broadcast, mpsc, watch};

use super::command::Cleanup;
use super::wire::{self, Frame};
use super::{PaseoClient, PaseoConnection, PaseoError, PaseoEvent, PaseoGeneration};

const ROUTE_OPCODE: u8 = 0x30;
const ROUTE_ID_LIMIT: usize = 256;
const ROUTE_HEADER_LIMIT: usize = 259;
// The V1 carrier rounds down so sixfold JSON escaping still fits.
const MAX_ROUTED_FRAME: usize = (32 * 1024 * 1024 - ROUTE_HEADER_LIMIT).div_euclid(6);

pub(super) struct Route {
    origin: PaseoClient,
    generation: PaseoGeneration,
    state: watch::Receiver<PaseoConnection>,
    events: broadcast::Receiver<PaseoEvent>,
    scope_id: String,
    id: Option<String>,
    close: Option<mpsc::OwnedPermit<Cleanup>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct OpenReply {
    route_id: String,
}

impl Route {
    pub(super) async fn open(origin: &PaseoClient, expected: &str) -> Result<Self, PaseoError> {
        let state = origin.connection();
        let events = origin.subscribe();
        let generation = origin.wait_connected().await?;
        let close = origin
            .cleanup
            .clone()
            .try_reserve_owned()
            .map_err(|error| match error {
                mpsc::error::TrySendError::Full(_) => PaseoError::Busy,
                mpsc::error::TrySendError::Closed(_) => PaseoError::Disconnected,
            })?;
        let scope_id = uuid::Uuid::new_v4().to_string();
        // Install the scope guard before awaiting the open response. If the
        // caller vanishes mid-open, the daemon can still cancel by scope ID.
        let mut route = Self {
            origin: origin.clone(),
            generation,
            state,
            events,
            scope_id,
            id: None,
            close: Some(close),
        };
        let reply = origin.request_on(
            generation,
            json!({"type": "hosts.route.open.request", "serverId": expected, "scopeId": route.scope_id}),
            "hosts.route.open.response",
        ).await?;
        let payload = reply.get("payload").ok_or(PaseoError::Protocol)?;
        let OpenReply { route_id } =
            OpenReply::deserialize(payload).map_err(|_redacted| PaseoError::Protocol)?;
        validate_id(route_id.as_bytes())?;
        route.id = Some(route_id);
        Ok(route)
    }

    pub(super) async fn send(&self, frame: Frame) -> Result<(), PaseoError> {
        frame.check_size(MAX_ROUTED_FRAME)?;
        let id = self.id.as_deref().ok_or(PaseoError::Protocol)?;
        match frame {
            Frame::Text(text) => self.origin.send_on(self.generation, json!({
                "type": "hosts.route.frame.request", "routeId": id, "binary": false, "data": text,
            })).await,
            Frame::Binary(bytes) => self.origin.send_binary(self.generation, encode_frame(id, &bytes)?).await,
        }
    }

    pub(super) async fn receive(&mut self) -> Result<Frame, PaseoError> {
        let id = self.id.as_deref().ok_or(PaseoError::Protocol)?;
        loop {
            let generation = self.generation;
            let event = tokio::select! {
                // A disconnected parent invalidates even already queued route frames.
                biased;
                _ = self.state.wait_for(|state| !active_in(state, generation)) => return Err(PaseoError::Disconnected),
                event = self.events.recv() => match event {
                    Ok(event) => event,
                    Err(broadcast::error::RecvError::Closed) => return Err(PaseoError::Disconnected),
                    Err(broadcast::error::RecvError::Lagged(_)) => return Err(PaseoError::EventLagged),
                },
            };
            if event.generation() != generation {
                continue;
            }
            let inner = match event {
                PaseoEvent::Session { message, .. } => text_frame(id, &message)?,
                PaseoEvent::Binary { bytes, .. } => decode_frame(id, bytes)?,
            };
            if let Some(inner) = inner {
                inner.check_size(MAX_ROUTED_FRAME)?;
                return Ok(inner);
            }
        }
    }
}

impl Drop for Route {
    fn drop(&mut self) {
        let message = match &self.id {
            Some(id) => json!({"type": "hosts.route.close.request", "routeId": id}),
            None => json!({"type": "hosts.route.close.request", "scopeId": self.scope_id}),
        };
        if let Some(permit) = self.close.take()
            && let Ok(frame) = wire::session_frame(message)
        {
            // The normal mailbox can be full during navigation. The route has
            // owned this close slot since before its open request could reach the daemon.
            drop(permit.send(Cleanup {
                generation: self.generation,
                frame,
            }));
        }
    }
}

fn active_in(state: &PaseoConnection, expected: PaseoGeneration) -> bool {
    matches!(state, PaseoConnection::Connected { generation, .. } if *generation == expected)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RouteData {
    data: String,
    binary: bool,
}

fn text_frame(id: &str, message: &Value) -> Result<Option<Frame>, PaseoError> {
    let kind = wire::message_type(message)?;
    if !matches!(kind, "hosts.route.frame" | "hosts.route.closed") {
        return Ok(None);
    }
    let payload = message.get("payload").ok_or(PaseoError::Protocol)?;
    if payload.get("subscriptionId").and_then(Value::as_str) != Some(id) {
        return Ok(None);
    }
    if kind == "hosts.route.closed" {
        return Err(match payload.get("code").and_then(Value::as_str) {
            Some("server_id_mismatch") => PaseoError::IdentityMismatch,
            Some("authentication_failed") => PaseoError::CredentialRejected,
            _ => PaseoError::HostOffline,
        });
    }
    let frame = RouteData::deserialize(payload).map_err(|_redacted| PaseoError::Protocol)?;
    if frame.binary {
        return Err(PaseoError::Protocol);
    }
    Ok(Some(Frame::Text(frame.data)))
}

fn validate_id(id: &[u8]) -> Result<(), PaseoError> {
    if id.is_empty() || id.len() > ROUTE_ID_LIMIT {
        return Err(PaseoError::Protocol);
    }
    Ok(())
}

fn encode_frame(id: &str, payload: &Bytes) -> Result<Bytes, PaseoError> {
    let id = id.as_bytes();
    validate_id(id)?;
    let length = u16::try_from(id.len()).map_err(|_redacted| PaseoError::Protocol)?;
    let capacity = ROUTE_HEADER_LIMIT.saturating_add(payload.len());
    let mut bytes = BytesMut::with_capacity(capacity);
    bytes.put_u8(ROUTE_OPCODE);
    bytes.put_u16(length);
    bytes.put_slice(id);
    bytes.put_slice(payload);
    Ok(bytes.freeze())
}

fn decode_frame(id: &str, mut bytes: Bytes) -> Result<Option<Frame>, PaseoError> {
    if bytes.first() != Some(&ROUTE_OPCODE) {
        return Ok(None);
    }
    if bytes.len() < 3 {
        return Err(PaseoError::Protocol);
    }
    bytes.advance(1);
    let length = usize::from(bytes.get_u16());
    if length > bytes.len() || length > ROUTE_ID_LIMIT || length == 0 {
        return Err(PaseoError::Protocol);
    }
    let route = bytes.split_to(length);
    let route = std::str::from_utf8(&route).map_err(|_redacted| PaseoError::Protocol)?;
    Ok((route == id).then_some(Frame::Binary(bytes)))
}

#[cfg(test)]
mod tests {
    use bytes::Bytes;

    use super::{Frame, PaseoError, decode_frame, encode_frame};

    #[test]
    fn route_header_preserves_terminal_frame_and_rejects_other_routes() {
        let terminal = Bytes::from_static(b"\x01\x04data");
        let routed = encode_frame("route", &terminal);
        assert_eq!(
            routed.as_deref(),
            Ok(b"0\x00\x05route\x01\x04data".as_slice())
        );
        assert!(matches!(
            routed
                .as_ref()
                .map(|bytes| decode_frame("other", bytes.clone())),
            Ok(Ok(None))
        ));
        assert!(
            matches!(routed.and_then(|bytes| decode_frame("route", bytes)), Ok(Some(Frame::Binary(bytes))) if bytes == terminal)
        );
        assert!(matches!(
            decode_frame("route", Bytes::from_static(b"0\x00\x05bad")),
            Err(PaseoError::Protocol)
        ));
    }
}
