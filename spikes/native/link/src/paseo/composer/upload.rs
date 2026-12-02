//! Paseo uploads are paired JSON control messages and generation-bound binary
//! frames. A file becomes a prompt attachment only after the daemon returns it.

use std::time::Duration;

use bytes::{BufMut as _, BytesMut};
use serde::{Deserialize, Serialize};
use tokio::sync::broadcast;

use super::{
    PaseoClient, PaseoError, PaseoGeneration, SendError,
    attachment::{Attachment, UploadedFile},
};
use crate::paseo::transport::{PaseoConnection, PaseoEvent};

const CHUNK_BYTES: usize = 128 * 1024;
const UPLOAD_TIMEOUT: Duration = Duration::from_secs(120);

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct UploadRequest<'a> {
    #[serde(rename = "type")]
    kind: RequestKind,
    request_id: &'a str,
    file_name: &'a str,
    mime_type: &'a str,
    size: usize,
    modified_at: &'a str,
}

#[derive(Serialize)]
enum RequestKind {
    #[serde(rename = "file.upload.request")]
    Upload,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Begin<'a> {
    mime: &'a str,
    size: usize,
    encoding: Encoding,
    modified_at: &'a str,
    file_name: &'a str,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
enum Encoding {
    Binary,
}

#[derive(Deserialize)]
struct Reply {
    payload: Payload,
}

#[derive(Deserialize)]
struct Payload {
    file: Option<UploadedFile>,
    error: Option<String>,
}

pub(super) async fn upload(
    client: &PaseoClient,
    generation: PaseoGeneration,
    file: &Attachment,
) -> Result<UploadedFile, SendError> {
    tokio::time::timeout(UPLOAD_TIMEOUT, exchange(client, generation, file))
        .await
        .map_err(SendError::UploadTimeout)?
}

async fn exchange(
    client: &PaseoClient,
    generation: PaseoGeneration,
    file: &Attachment,
) -> Result<UploadedFile, SendError> {
    let request_id = uuid::Uuid::new_v4().to_string();
    let modified_at = chrono::Utc::now().to_rfc3339();
    let begin = Begin {
        mime: file.mime.as_str(),
        size: file.size(),
        encoding: Encoding::Binary,
        modified_at: &modified_at,
        file_name: file.name(),
    };
    let request = UploadRequest {
        kind: RequestKind::Upload,
        request_id: &request_id,
        file_name: begin.file_name,
        mime_type: begin.mime,
        size: begin.size,
        modified_at: begin.modified_at,
    };
    let events = client.subscribe();
    let mut state = client.connection();
    client
        .send_on(generation, serde_json::to_value(request)?)
        .await?;
    let reply = receipt(events, generation, &request_id);
    tokio::pin!(reply);
    let retired = state.wait_for(|connection| {
        !matches!(connection, PaseoConnection::Connected { generation: current, .. } if *current == generation)
    });
    tokio::pin!(retired);
    tokio::select! {
        response = &mut reply => return response,
        result = stream(client, generation, &request_id, file, begin) => result?,
        _ = &mut retired => return Err(SendError::UploadDisconnected),
    }
    tokio::select! {
        response = &mut reply => response,
        _ = &mut retired => Err(SendError::UploadDisconnected),
    }
}

async fn stream(
    client: &PaseoClient,
    generation: PaseoGeneration,
    id: &str,
    file: &Attachment,
    begin: Begin<'_>,
) -> Result<(), SendError> {
    let metadata = serde_json::to_vec(&begin)?;
    let len = u16::try_from(metadata.len()).map_err(SendError::UploadFrameSize)?;
    let room = 2_usize.saturating_add(metadata.len());
    let mut frame = frame_header(Opcode::Begin, id, room)?;
    frame.put_u16(len);
    frame.put_slice(&metadata);
    client.send_binary(generation, frame.freeze()).await?;
    for chunk in file.bytes.chunks(CHUNK_BYTES) {
        let mut frame = frame_header(Opcode::Chunk, id, chunk.len())?;
        frame.put_slice(chunk);
        client.send_binary(generation, frame.freeze()).await?;
    }
    let end = frame_header(Opcode::End, id, 0)?.freeze();
    client.send_binary(generation, end).await?;
    Ok(())
}

#[derive(Clone, Copy)]
enum Opcode {
    Begin,
    Chunk,
    End,
}

impl Opcode {
    const fn byte(self) -> u8 {
        match self {
            Self::Begin => 0x10,
            Self::Chunk => 0x11,
            Self::End => 0x12,
        }
    }
}

fn frame_header(opcode: Opcode, id: &str, body: usize) -> Result<BytesMut, SendError> {
    let id_len = u8::try_from(id.len()).map_err(SendError::UploadFrameSize)?;
    let room = 2_usize.saturating_add(id.len()).saturating_add(body);
    let mut frame = BytesMut::with_capacity(room);
    frame.put_u8(opcode.byte());
    frame.put_u8(id_len);
    frame.put_slice(id.as_bytes());
    Ok(frame)
}

async fn receipt(
    mut events: broadcast::Receiver<PaseoEvent>,
    generation: PaseoGeneration,
    request_id: &str,
) -> Result<UploadedFile, SendError> {
    loop {
        let event = events.recv().await.map_err(|error| match error {
            broadcast::error::RecvError::Lagged(_) => SendError::UploadResponseLost,
            broadcast::error::RecvError::Closed => SendError::UploadDisconnected,
        })?;
        let PaseoEvent::Session {
            generation: source,
            message,
        } = event
        else {
            continue;
        };
        if source != generation {
            continue;
        }
        let kind = message.get("type").and_then(serde_json::Value::as_str);
        let id = message
            .get("payload")
            .and_then(|payload| payload.get("requestId"))
            .or_else(|| message.get("requestId"))
            .and_then(serde_json::Value::as_str);
        if id != Some(request_id) {
            continue;
        }
        match kind {
            Some("file.upload.response") => {
                let decoded = serde_json::from_value::<Reply>((*message).clone())?.payload;
                if let Some(error) = decoded.error {
                    return Err(SendError::Upload(error));
                }
                return decoded.file.ok_or_else(|| {
                    SendError::Upload("The daemon did not return an upload reference.".to_owned())
                });
            }
            Some("rpc_error") => return Err(SendError::Transport(PaseoError::Refused)),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_header_matches_paseo_wire() {
        let mut frame = frame_header(Opcode::Begin, "key", 4).unwrap();
        frame.put_u16(2);
        frame.put_slice(b"{}");
        assert_eq!(&frame[..], b"\x10\x03key\x00\x02{}");
        assert_eq!(
            &frame_header(Opcode::End, "key", 0).unwrap()[..],
            b"\x12\x03key"
        );
    }
}
