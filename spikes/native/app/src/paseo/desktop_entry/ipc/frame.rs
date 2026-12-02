//! One bounded argv frame and an enqueue receipt, never a shell command.
//! The primary reuses its own argv parser even after peer admission.

use std::{ffi::OsString, io};

use tokio::io::{AsyncRead, AsyncReadExt as _, AsyncWrite, AsyncWriteExt as _};

use super::{LaunchEvent, Publisher, invalid};
use crate::paseo::desktop_entry::input;

const MAX_FRAME: usize = 128 * 1024;
const ACCEPTED: u8 = 1;
const REFUSED: u8 = 2;
const RECEIVED: u8 = 3;

pub(super) fn encode(args: &[OsString]) -> io::Result<Vec<u8>> {
    let mut frame = Vec::new();
    for (index, arg) in args.iter().enumerate() {
        let arg = arg.to_str().ok_or_else(invalid)?;
        if arg.is_empty() || arg.contains('\0') {
            return Err(invalid());
        }
        if index != 0 {
            frame.push(0);
        }
        frame.extend_from_slice(arg.as_bytes());
    }
    if frame.len() > MAX_FRAME {
        return Err(invalid());
    }
    Ok(frame)
}

pub(super) async fn send(
    stream: &mut (impl AsyncRead + AsyncWrite + Unpin),
    frame: &[u8],
) -> io::Result<()> {
    let len = u32::try_from(frame.len()).map_err(io::Error::other)?;
    stream.write_u32(len).await?;
    stream.write_all(frame).await?;
    stream.flush().await?;
    let receipt = stream.read_u8().await?;
    // DisconnectNamedPipe discards unread output. A reverse receipt lets its
    // server release the pipe only after the launcher has read the outcome.
    stream.write_u8(RECEIVED).await?;
    stream.flush().await?;
    if receipt != ACCEPTED {
        return Err(invalid());
    }
    Ok(())
}

pub(super) async fn receive(
    stream: &mut (impl AsyncRead + AsyncWrite + Unpin),
    publisher: &Publisher,
) -> io::Result<()> {
    let len = usize::try_from(stream.read_u32().await?).map_err(io::Error::other)?;
    if len > MAX_FRAME {
        return Err(invalid());
    }
    let mut frame = vec![0; len];
    let _bytes_read = stream.read_exact(&mut frame).await?;
    let event = tokio::task::spawn_blocking(move || decode(&frame))
        .await
        .map_err(io::Error::other)??;
    let accepted = event.is_some_and(|event| publisher.publish(event));
    stream
        .write_u8(if accepted { ACCEPTED } else { REFUSED })
        .await?;
    stream.flush().await?;
    if stream.read_u8().await? != RECEIVED {
        return Err(invalid());
    }
    Ok(())
}

fn decode(frame: &[u8]) -> io::Result<Option<LaunchEvent>> {
    if frame.is_empty() {
        return Ok(Some(LaunchEvent::Reopen));
    }
    let text = std::str::from_utf8(frame).map_err(io::Error::other)?;
    // Limiting the split prevents an overlong sequence of zero-length args
    // from becoming even a transient heap allocation for each separator.
    let args = text.splitn(3, '\0').map(OsString::from);
    Ok(input::argv(args).map(LaunchEvent::Navigate))
}
