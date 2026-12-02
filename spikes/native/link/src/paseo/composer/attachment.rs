//! Retain selected bytes and shared file metadata until a send settles.

use std::{
    fmt, fs,
    io::{self, Read},
    num::TryFromIntError,
    path::Path,
};

use base64::{Engine as _, engine::general_purpose::STANDARD};
use bytes::Bytes;
use serde::{Deserialize, Serialize};
use vessel_app_view::composer::attach::{attachment_name, mime_of};
use vessel_proto::{AttachmentName, conversation::MimeType};

/// Match the TS client's 50 MiB upload limit and bound total retained bytes.
pub const MAX_ATTACHMENT_BYTES: usize = 50 * 1024 * 1024;
/// Cap a draft's number of open file reads and retained upload references.
pub const MAX_ATTACHMENTS: usize = 8;
// Keep a request's inline frames bounded. Larger images are binary attachments.
const MAX_INLINE_IMAGE_BYTES: usize = 2 * 1024 * 1024;

/// User-selected attachment bytes. Transport takes these by reference.
#[derive(Clone)]
pub struct Attachment {
    pub(super) name: AttachmentName,
    pub(super) mime: MimeType,
    pub(super) bytes: Bytes,
}

impl fmt::Debug for Attachment {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Attachment")
            .field("size", &self.bytes.len())
            .finish_non_exhaustive()
    }
}

/// Intake errors are shown before a prompt can consume a partial selection.
#[derive(Debug, thiserror::Error)]
pub enum AttachmentError {
    /// The file or its selected path could not be read.
    #[error("Could not read the attachment: {0}")]
    Read(#[from] io::Error),
    /// A special file must never be read as prompt content.
    #[error("Choose a regular file.")]
    NotFile,
    /// The selected bytes would exceed the draft's attachment quota.
    #[error("Attachments are limited to 50 MiB in total.")]
    TooLarge,
    /// The bounded read size must fit the file API's byte count.
    #[error("Could not represent the attachment byte limit.")]
    ByteLimit(#[source] TryFromIntError),
    /// The selected entries exceed the number of attachments per prompt.
    #[error("Up to {MAX_ATTACHMENTS} attachments are supported per prompt.")]
    TooMany,
    /// The existing attachment name/type rules refused its metadata.
    #[error("The attachment has an invalid name or file type.")]
    InvalidMetadata,
    /// GPUI supplied a clipboard image format this client cannot represent.
    #[error("This clipboard image format is unsupported.")]
    ImageFormat,
}

impl Attachment {
    /// Read a picked file within the draft's remaining budget.
    ///
    /// # Errors
    ///
    /// Refuses unreadable/nonregular files, invalid names and over-limit bytes.
    pub fn read(path: &Path, remaining: usize) -> Result<Self, AttachmentError> {
        let name = path
            .file_name()
            .ok_or(AttachmentError::InvalidMetadata)?
            .to_string_lossy();
        let metadata = path.metadata()?;
        if !metadata.is_file() {
            return Err(AttachmentError::NotFile);
        }
        let limit = u64::try_from(remaining.min(MAX_ATTACHMENT_BYTES))
            .map_err(AttachmentError::ByteLimit)?;
        if metadata.len() > limit {
            return Err(AttachmentError::TooLarge);
        }
        let mut bytes = Vec::new();
        // A file can grow after stat. Read one extra byte so with_bytes
        // can detect that from the resulting buffer.
        let _bytes_read = fs::File::open(path)?
            .take(limit.saturating_add(1))
            .read_to_end(&mut bytes)?;
        Self::with_bytes(&name, bytes, remaining)
    }

    /// Retain an image copied from the platform clipboard.
    ///
    /// # Errors
    ///
    /// Refuses unsupported image encodings or over-limit bytes.
    pub fn image(mime: &str, bytes: Vec<u8>, remaining: usize) -> Result<Self, AttachmentError> {
        let name = match mime {
            "image/png" => "pasted-image.png",
            "image/jpeg" => "pasted-image.jpg",
            "image/gif" => "pasted-image.gif",
            "image/webp" => "pasted-image.webp",
            _ => return Err(AttachmentError::ImageFormat),
        };
        Self::with_bytes(name, bytes, remaining)
    }

    fn with_bytes(name: &str, bytes: Vec<u8>, remaining: usize) -> Result<Self, AttachmentError> {
        if bytes.len() > remaining.min(MAX_ATTACHMENT_BYTES) {
            return Err(AttachmentError::TooLarge);
        }
        let name =
            attachment_name(name, "attachment.bin").ok_or(AttachmentError::InvalidMetadata)?;
        let mime = mime_of(name.as_str()).ok_or(AttachmentError::InvalidMetadata)?;
        Ok(Self {
            name,
            mime,
            bytes: Bytes::from(bytes),
        })
    }

    /// Display only the basename, never the locally selected path.
    #[must_use]
    pub fn name(&self) -> &str {
        self.name.as_str()
    }

    /// Bytes charged to the retaining draft.
    #[must_use]
    pub fn size(&self) -> usize {
        self.bytes.len()
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Image {
    mime_type: MimeType,
    data: String,
}

impl Image {
    pub(super) fn inline(file: &Attachment) -> Option<Self> {
        let mime_type = file.mime.clone();
        let supported = matches!(
            mime_type.as_str(),
            "image/png" | "image/jpeg" | "image/gif" | "image/webp"
        );
        (supported && !file.bytes.is_empty() && file.size() <= MAX_INLINE_IMAGE_BYTES).then(|| {
            Self {
                mime_type,
                data: STANDARD.encode(&file.bytes),
            }
        })
    }
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct UploadedFile {
    #[serde(rename = "type")]
    kind: UploadedFileKind,
    id: String,
    file_name: String,
    mime_type: String,
    size: usize,
    path: String,
}

#[derive(Serialize, Deserialize)]
enum UploadedFileKind {
    #[serde(rename = "uploaded_file")]
    UploadedFile,
}
