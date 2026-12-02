//! Terminal slot framing. Other binary channel families share the same socket.

use bytes::{BufMut as _, Bytes, BytesMut};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::sync::broadcast;
use vessel_app_view::terminal::{GridSize, ScrollbackLines};
use vessel_proto::ResizeIntent;

use super::super::transport::{PaseoEvent, PaseoGeneration};
use super::wire::{Exited, SubscriptionId, borrow_payload};
use super::{TerminalError, TerminalId, Terminals};

const OUTPUT: u8 = 0x01;
const INPUT: u8 = 0x02;
const RESIZE: u8 = 0x03;
const LEGACY_RESTORE: u8 = 0x05;
const REPLAY_BEGIN: u8 = 0x06;
const REPLAY_DATA: u8 = 0x07;
const REPLAY_END: u8 = 0x08;

/// One terminal-owned event after demultiplexing the shared transport.
#[derive(Debug)]
pub enum StreamEvent {
    /// Live terminal output.
    Output(Bytes),
    /// Older daemons deliver a complete ANSI replacement in one message.
    Restore(Bytes),
    /// Start replacing the screen with chunked ANSI history at the daemon's size.
    ReplayBegin {
        /// Grid dimensions used by the daemon's ANSI replay.
        size: GridSize,
        /// History retained by the daemon before serializing.
        retained: ScrollbackLines,
    },
    /// More history bytes. An escape or a UTF-8 sequence may span chunks.
    ReplayData(Bytes),
    /// The snapshot is complete; later bytes are live output.
    ReplayEnd,
    /// The PTY exited and will send no further bytes.
    Exited,
}

/// The terminal attachment owns a slot only on its original connection.
#[derive(Debug)]
pub struct TerminalStream {
    terminals: Terminals,
    terminal: TerminalId,
    subscription: Option<SubscriptionId>,
    slot: u8,
    events: broadcast::Receiver<PaseoEvent>,
}

impl TerminalStream {
    pub(super) const fn new(
        terminals: Terminals,
        terminal: TerminalId,
        slot: u8,
        subscription: Option<SubscriptionId>,
        events: broadcast::Receiver<PaseoEvent>,
    ) -> Self {
        Self {
            terminals,
            terminal,
            subscription,
            slot,
            events,
        }
    }

    /// The daemon identity that owns this attachment.
    #[must_use]
    pub const fn terminal(&self) -> &TerminalId {
        &self.terminal
    }

    /// Read the next event for the owned generation, subscription and slot.
    ///
    /// # Errors
    ///
    /// Returns an error for a broken observation or a missed frame.
    pub async fn next(&mut self) -> Result<StreamEvent, TerminalError> {
        loop {
            match self
                .events
                .recv()
                .await
                .map_err(|error| receive_error(&error))?
            {
                PaseoEvent::Binary { generation, bytes } => {
                    if generation == self.terminals.generation
                        && let Some(event) = decode(self.slot, &bytes)?
                    {
                        return Ok(event);
                    }
                }
                PaseoEvent::Session {
                    generation,
                    message,
                } => {
                    if generation == self.terminals.generation
                        && message.get("type").and_then(Value::as_str)
                            == Some("terminal_stream_exit")
                    {
                        let exit: Exited = borrow_payload(&message)?;
                        if exit.terminal_id == self.terminal
                            && exit.subscription_id == self.subscription
                        {
                            return if exit.error.is_some() {
                                Err(TerminalError::Refused)
                            } else {
                                Ok(StreamEvent::Exited)
                            };
                        }
                    }
                }
            }
        }
    }

    /// Send user input as UTF-8 bytes to the attached PTY.
    ///
    /// # Errors
    ///
    /// Reports a transport refusal or stale slot generation.
    pub async fn input(&self, text: &str) -> Result<(), TerminalError> {
        self.send(INPUT, text.as_bytes()).await
    }

    /// Set the PTY geometry as a focus claim or an ongoing size update.
    ///
    /// # Errors
    ///
    /// Reports a protocol encoding or transport error.
    pub async fn resize(&self, size: GridSize, intent: ResizeIntent) -> Result<(), TerminalError> {
        let intent = match intent {
            ResizeIntent::Claim => "claim",
            ResizeIntent::Update => "update",
        };
        let bytes = serde_json::to_vec(&Resize {
            rows: size.rows(),
            cols: size.cols(),
            intent,
        })?;
        self.send(RESIZE, &bytes).await
    }

    async fn send(&self, opcode: u8, payload: &[u8]) -> Result<(), TerminalError> {
        self.terminals
            .client
            .send_binary(
                self.terminals.generation,
                encode(opcode, self.slot, payload),
            )
            .await?;
        Ok(())
    }

    /// Detach the observer without killing the shell.
    pub async fn release(self) {
        self.terminals
            .detach(&self.terminal, self.subscription.as_ref())
            .await;
    }
}

#[derive(Serialize)]
struct Resize {
    rows: u16,
    cols: u16,
    intent: &'static str,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ReplayMetadata {
    rows: u16,
    cols: u16,
    retained_history_lines: u32,
}

fn decode(slot: u8, bytes: &Bytes) -> Result<Option<StreamEvent>, TerminalError> {
    let [opcode, incoming, ..] = bytes.as_ref() else {
        return Ok(None);
    };
    if *incoming != slot {
        return Ok(None);
    }
    let payload = bytes.slice(2..);
    Ok(Some(match *opcode {
        OUTPUT => StreamEvent::Output(payload),
        LEGACY_RESTORE => StreamEvent::Restore(payload),
        REPLAY_BEGIN => {
            let replay: ReplayMetadata = serde_json::from_slice(&payload)?;
            let Ok(size) = GridSize::within(replay.cols, replay.rows) else {
                return Err(TerminalError::Replay);
            };
            StreamEvent::ReplayBegin {
                size,
                retained: ScrollbackLines::clamped(u64::from(replay.retained_history_lines)),
            }
        }
        REPLAY_DATA => StreamEvent::ReplayData(payload),
        REPLAY_END => StreamEvent::ReplayEnd,
        _ => return Ok(None),
    }))
}

fn encode(opcode: u8, slot: u8, payload: &[u8]) -> Bytes {
    let mut bytes = BytesMut::with_capacity(payload.len().saturating_add(2));
    bytes.put_u8(opcode);
    bytes.put_u8(slot);
    bytes.extend_from_slice(payload);
    bytes.freeze()
}

pub(super) fn skip_to_receipt(
    events: &mut broadcast::Receiver<PaseoEvent>,
    owned: PaseoGeneration,
    request: &str,
) -> Result<(), TerminalError> {
    loop {
        let Some(event) = events.try_recv().map(Some).or_else(|error| match error {
            broadcast::error::TryRecvError::Empty => Ok(None),
            broadcast::error::TryRecvError::Closed => Err(TerminalError::Disconnected),
            broadcast::error::TryRecvError::Lagged(_) => Err(TerminalError::Lagged),
        })?
        else {
            // The shared transport publishes the correlated response before waking its waiter.
            return Err(TerminalError::Lagged);
        };
        if let PaseoEvent::Session {
            generation,
            message,
        } = event
            && generation == owned
            && message.get("type").and_then(Value::as_str) == Some("subscribe_terminal_response")
            && message
                .pointer("/payload/requestId")
                .and_then(Value::as_str)
                == Some(request)
        {
            return Ok(());
        }
    }
}

pub(super) const fn receive_error(error: &broadcast::error::RecvError) -> TerminalError {
    match error {
        broadcast::error::RecvError::Closed => TerminalError::Disconnected,
        broadcast::error::RecvError::Lagged(_) => TerminalError::Lagged,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slot_routing_preserves_split_ansi_and_ignores_other_channels() {
        let data = b"\x1b[";
        assert!(decode(5, &encode(REPLAY_DATA, 6, data)).unwrap().is_none());
        assert!(decode(5, &encode(0x20, 5, data)).unwrap().is_none());
        let Some(StreamEvent::ReplayData(bytes)) =
            decode(5, &encode(REPLAY_DATA, 5, data)).unwrap()
        else {
            panic!("missing replay data");
        };
        assert_eq!(bytes.as_ref(), data);
        assert_eq!(encode(INPUT, 255, b"key").as_ref(), b"\x02\xffkey");
    }

    #[test]
    fn replay_metadata_matches_the_typescript_router() {
        let begin = encode(
            REPLAY_BEGIN,
            0,
            br#"{"rows":24,"cols":80,"retainedHistoryLines":12}"#,
        );
        let Some(StreamEvent::ReplayBegin { size, retained }) = decode(0, &begin).unwrap() else {
            panic!("missing replay begin");
        };
        assert_eq!(size, GridSize::STANDARD);
        assert_eq!(retained.get(), 12);
        assert!(decode(0, &encode(REPLAY_BEGIN, 0, b"{}")).is_err());
    }
}
