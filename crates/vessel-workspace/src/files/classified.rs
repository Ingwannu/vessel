//! Whole-content classification for the workspace page read. The page
//! and the observer's revision hash refer to the same bytes, including
//! on files beyond the smaller guarded-write limit.

use std::fs::File;
use std::io::Read;
use std::ops::Range;
use std::path::Path;

use sha2::{Digest as _, Sha256};
use tokio_util::sync::CancellationToken;
use vessel_proto::workspace::panel_files::MAX_FILE_BYTES;
use vessel_proto::workspace::{ContentHash, FileContent, FileRead, RelPath};

use super::{FileError, read_up_to, version_from_metadata};

const BLOCK: usize = 64 * 1024;
const UTF8_TAIL: usize = 3;

pub(super) fn read(
    file: &mut File,
    path: &RelPath,
    resolved: &Path,
    offset: u64,
    limit: u32,
    cancel: &CancellationToken,
) -> Result<FileRead, FileError> {
    let start = file.metadata().map_err(FileError::Io)?;
    let mut version = version_from_metadata(&start);
    if version.size > MAX_FILE_BYTES {
        return Err(FileError::TransferTooLarge);
    }
    if offset > version.size {
        return Err(FileError::Offset);
    }
    let wanted = offset..offset.saturating_add(u64::from(limit));
    let scan = scan(
        file,
        version.size,
        &wanted,
        binary_extension(resolved),
        cancel,
    )?;
    let end = file.metadata().map_err(FileError::Io)?;
    if end.len() != version.size || end.modified().ok() != start.modified().ok() {
        return Err(FileError::Changed(path.clone()));
    }
    let Some(scan) = scan else {
        return Err(FileError::Changed(path.clone()));
    };
    version.hash = Some(scan.hash);
    let content = if scan.text {
        text_page(&scan.page, offset, version.size)?
    } else {
        FileContent::Binary
    };
    Ok(FileRead { version, content })
}

struct Scan {
    hash: ContentHash,
    page: Vec<u8>,
    text: bool,
}

/// A short stream lost its advertised revision. Keep no more than the
/// requested page and one block, including a split UTF-8 code point.
fn scan(
    file: &mut impl Read,
    size: u64,
    wanted: &Range<u64>,
    known_binary: bool,
    cancel: &CancellationToken,
) -> Result<Option<Scan>, FileError> {
    let mut digest = Sha256::new();
    let mut buffer = vec![0_u8; BLOCK + UTF8_TAIL];
    let mut page = Vec::new();
    let mut kind = Kind {
        tail: (!known_binary).then_some(0),
        controls: 0,
    };
    let mut position = 0_u64;
    while position < size {
        if cancel.is_cancelled() {
            return Err(FileError::Task);
        }
        let block_len = usize::try_from(size.saturating_sub(position))
            .unwrap_or(BLOCK)
            .min(BLOCK);
        let tail = kind.tail.unwrap_or(0);
        let filled = buffer
            .get_mut(..tail.saturating_add(block_len))
            .ok_or(FileError::Task)?;
        let fresh = filled.get_mut(tail..).ok_or(FileError::Task)?;
        if read_up_to(file, fresh)? != block_len {
            return Ok(None);
        }
        if kind.tail.is_some() {
            capture(fresh, position, wanted, &mut page)?;
        }
        digest.update(fresh);
        kind.feed(filled, tail);
        position =
            position.saturating_add(u64::try_from(block_len).map_err(|_invalid| FileError::Task)?);
    }
    if cancel.is_cancelled() {
        return Err(FileError::Task);
    }
    Ok(Some(Scan {
        hash: ContentHash::from_sha256(digest.finalize().into()),
        page,
        text: kind.is_text(size),
    }))
}

fn text_page(bytes: &[u8], offset: u64, size: u64) -> Result<FileContent, FileError> {
    let content = crate::text::page(&[], bytes, offset, size);
    match &content {
        FileContent::Text { next, .. } if *next != Some(offset) => Ok(content),
        FileContent::Text { .. } | FileContent::Binary | FileContent::Unknown => {
            Err(FileError::TextPage)
        }
    }
}

/// The pinned explorer gives image formats and these binaries precedence
/// over UTF-8. Their viewers obtain bytes through the binary path.
fn binary_extension(path: &Path) -> bool {
    path.extension()
        .and_then(std::ffi::OsStr::to_str)
        .is_some_and(|ext| {
            matches!(
                ext.to_ascii_lowercase().as_str(),
                "png"
                    | "jpg"
                    | "jpeg"
                    | "gif"
                    | "webp"
                    | "svg"
                    | "pdf"
                    | "zip"
                    | "gz"
                    | "mp3"
                    | "mp4"
                    | "woff2"
            )
        })
}

fn capture(
    bytes: &[u8],
    position: u64,
    wanted: &Range<u64>,
    page: &mut Vec<u8>,
) -> Result<(), FileError> {
    let width = u64::try_from(bytes.len()).map_err(|_invalid| FileError::Task)?;
    let first = wanted.start.saturating_sub(position).min(width);
    let last = wanted.end.saturating_sub(position).min(width);
    let first = usize::try_from(first).map_err(|_invalid| FileError::Task)?;
    let last = usize::try_from(last).map_err(|_invalid| FileError::Task)?;
    page.extend_from_slice(bytes.get(first..last).ok_or(FileError::Task)?);
    Ok(())
}

struct Kind {
    /// Bytes of a split code point, or `None` once the file is binary.
    tail: Option<usize>,
    controls: u64,
}

impl Kind {
    fn feed(&mut self, filled: &mut [u8], prefix: usize) {
        if self.tail.is_none() {
            return;
        }
        for byte in filled.get(prefix..).unwrap_or_default() {
            match *byte {
                0 => {
                    self.tail = None;
                    return;
                }
                1..=8 | 11 | 12 | 14..=31 | 127 => {
                    self.controls = self.controls.saturating_add(1);
                }
                _ => {}
            }
        }
        self.tail = match std::str::from_utf8(filled) {
            Ok(_) => Some(0),
            Err(error) if error.error_len().is_none() => {
                let split = error.valid_up_to();
                filled.copy_within(split.., 0);
                Some(filled.len().saturating_sub(split))
            }
            Err(_) => None,
        };
    }

    fn is_text(&self, size: u64) -> bool {
        // Withhold text for an incomplete trailing character or more
        // than 30% control bytes, matching Paseo's streamed reads.
        self.tail == Some(0) && self.controls.saturating_mul(10) <= size.saturating_mul(3)
    }
}

#[cfg(test)]
mod tests;
