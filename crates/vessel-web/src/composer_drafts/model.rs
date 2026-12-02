use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use vessel_proto::{NodeId, ProjectId, SessionId, WorktreeId};

use crate::wire::{DraftKey, DraftText};

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum Place {
    Project { project: ProjectId },
    Worktree { worktree: WorktreeId },
    Session { session: SessionId },
}

/// The adjacent layout may rename a host alias or open another session.
/// Neither operation changes the canonical owner of the workspace's draft.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum Key {
    New,
    Session { node: NodeId, session: SessionId },
    Workspace { node: NodeId, place: Place },
}

impl Key {
    pub(super) fn legacy(&self) -> Option<DraftKey> {
        match self {
            Self::New => Some(DraftKey::New),
            Self::Session { session, .. } => Some(DraftKey::Session { session: *session }),
            Self::Workspace { .. } => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Lifecycle {
    Active,
    Sent,
    Abandoned,
}

#[derive(Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct File {
    pub(super) id: String,
    pub(super) name: String,
    pub(super) mime: String,
    pub(super) size: u64,
}

#[derive(Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum ContextKind {
    Comment,
    Review,
    Check,
    File,
}

#[derive(Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Context {
    kind: ContextKind,
    id: String,
    title: String,
    detail: Option<String>,
    text: String,
}

#[derive(Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Input {
    pub(super) text: DraftText,
    pub(super) files: Vec<File>,
    pub(super) context: Vec<Context>,
}

impl Input {
    pub(super) fn empty(&self) -> bool {
        self.text.is_empty() && self.files.is_empty() && self.context.is_empty()
    }
}

#[derive(Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Entry {
    pub(super) key: Key,
    /// A closed editor's identity can never name its replacement.
    pub(super) id: String,
    pub(super) revision: u64,
    pub(super) at: DateTime<Utc>,
    pub(super) lifecycle: Lifecycle,
    pub(super) input: Option<Input>,
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Version {
    pub(super) revision: u64,
    pub(super) present: bool,
    pub(super) id: Option<String>,
}

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum Request {
    Read {
        key: Key,
    },
    Write {
        key: Key,
        base: Version,
        lifecycle: Lifecycle,
        input: Option<Input>,
    },
    Move {
        key: Key,
        base: Version,
        to: Key,
    },
    File {
        key: Key,
        id: String,
    },
}

#[derive(Serialize)]
pub(super) struct Snapshot {
    pub(super) revision: u64,
    pub(super) entry: Option<Entry>,
}

#[derive(Serialize)]
pub(super) struct Moved {
    pub(super) source: Snapshot,
    pub(super) destination: Snapshot,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Head {
    pub(super) key: Key,
    pub(super) revision: u64,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Document {
    pub(super) version: u32,
    pub(super) revision: u64,
    pub(super) entries: Vec<Entry>,
    pub(super) imported: Vec<DraftKey>,
    pub(super) heads: Vec<Head>,
}

impl Default for Document {
    fn default() -> Self {
        Self {
            version: 2,
            revision: 0,
            entries: Vec::new(),
            imported: Vec::new(),
            heads: Vec::new(),
        }
    }
}
