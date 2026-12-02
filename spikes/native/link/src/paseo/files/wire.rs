//! JSON Files replies from the pinned Paseo protocol.

use serde::{Deserialize, Serialize};
use vessel_proto::workspace::RelPath;

pub(super) fn path(path: &RelPath) -> &str {
    if path.is_root() { "." } else { path.as_str() }
}

#[derive(Deserialize)]
pub(super) struct Explorer {
    pub cwd: String,
    pub path: String,
    pub mode: Mode,
    pub directory: Option<Directory>,
    pub file: Option<File>,
    pub error: Option<String>,
}

#[derive(Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub(super) enum Mode {
    File,
    List,
}

#[derive(Deserialize)]
pub(super) struct Directory {
    pub path: String,
    pub entries: Vec<Entry>,
}

#[derive(Deserialize)]
pub(super) struct Entry {
    pub name: String,
    pub path: String,
    pub kind: EntryKind,
    pub size: u64,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum EntryKind {
    File,
    Directory,
}

#[derive(Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub(super) enum Kind {
    Text,
    Image,
    Binary,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct File {
    pub path: String,
    pub kind: Kind,
    pub encoding: String,
    pub content: Option<String>,
    pub size: u64,
    pub modified_at: String,
    pub revision: Option<String>,
}

#[derive(Deserialize)]
pub(super) struct Write {
    pub result: WriteResult,
}

#[derive(Deserialize)]
#[serde(tag = "status", rename_all = "lowercase")]
pub(super) enum WriteResult {
    Written {
        #[serde(rename = "modifiedAt")]
        modified_at: String,
        size: u64,
        revision: Option<String>,
    },
    Conflict,
    Error {
        error: String,
    },
}
