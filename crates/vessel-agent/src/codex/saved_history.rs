//! Persisted native messages, mirroring Paseo 0.18.1's ascending item pages.
//! The transport cannot load a thread into an interactive runner or send work.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use vessel_harness::{SavedMessage, SavedRole};
use vessel_proc::CommandSpec;
use vessel_proto::HarnessSessionId;

use super::read_probe::{self, ProbeError, ReadRequest};

const PAGE_SIZE: usize = 32;
const MAX_PAGES: usize = 128;
const MAX_MESSAGES: usize = 2_000;
const MAX_BYTES: usize = 8 * 1024 * 1024;
const MAX_TEXT: usize = 64 * 1024;
const MAX_KEY: usize = 4_096;

/// Observe exact saved Codex text over the prompt-free native transport.
/// An invalid identity, cursor, page or revision leaves history unchanged.
pub async fn codex_saved_messages(
    command: &CommandSpec,
    root: &Path,
    cwd: &Path,
    session: &HarnessSessionId,
    limit: Duration,
) -> Option<Vec<SavedMessage>> {
    read_probe::run(command, limit, |mut tx| async move {
        let initialized = tx.initialize().await?;
        let Some(reported_home) = initialized.codex_home.filter(|home| home.is_absolute()) else {
            return Err(ProbeError::Invalid);
        };
        if tokio::fs::canonicalize(reported_home).await.ok().as_deref() != Some(root) {
            return Err(ProbeError::Invalid);
        }
        let ask = ThreadRead {
            thread_id: session.as_str(),
            include_turns: false,
        };
        let opened = tx.required(&ask).await?.thread;
        if opened.id != session.as_str()
            || opened.cwd != cwd
            || !matches!(opened.status, Status::Idle | Status::NotLoaded)
        {
            return Err(ProbeError::Invalid);
        }
        let mut gathered = Messages::default();
        for turn in &opened.turns {
            if !turn.items.is_empty() {
                return Err(ProbeError::Invalid);
            }
        }
        match opened.history_mode {
            Mode::Legacy => {
                let loaded = tx
                    .required(&ThreadRead {
                        include_turns: true,
                        ..ask
                    })
                    .await?
                    .thread;
                if !opened.same_snapshot(&loaded) {
                    return Err(ProbeError::Invalid);
                }
                for turn in loaded.turns {
                    for item in turn.items {
                        gathered.push(&turn.id, item)?;
                    }
                }
            }
            Mode::Paginated => {
                pages(&mut tx, session, &mut gathered).await?;
            }
        }
        if !opened.same_snapshot(&tx.required(&ask).await?.thread) {
            return Err(ProbeError::Invalid);
        }
        Ok(gathered.rows)
    })
    .await
    .ok()
}

async fn pages(
    tx: &mut read_probe::Transaction,
    session: &HarnessSessionId,
    gathered: &mut Messages,
) -> Result<(), ProbeError> {
    let mut seen = HashSet::new();
    let mut cursor = None;
    for _page in 0..MAX_PAGES {
        let loaded = tx
            .required(&ItemPage {
                thread_id: session.as_str(),
                limit: PAGE_SIZE,
                sort_direction: Direction::Asc,
                cursor: cursor.as_deref(),
            })
            .await?;
        if loaded.data.len() > PAGE_SIZE {
            return Err(ProbeError::Invalid);
        }
        for row in loaded.data {
            gathered.push(&row.turn_id, row.item)?;
        }
        let Some(next) = loaded.next_cursor else {
            return Ok(());
        };
        if !valid_key(&next) || !seen.insert(next.clone()) {
            return Err(ProbeError::Invalid);
        }
        cursor = Some(next);
    }
    Err(ProbeError::Invalid)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ThreadRead<'a> {
    thread_id: &'a str,
    include_turns: bool,
}

impl ReadRequest for ThreadRead<'_> {
    type Response = ThreadReply;
    const METHOD: &'static str = "thread/read";
}

#[derive(Deserialize)]
struct ThreadReply {
    thread: Thread,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Thread {
    id: String,
    cwd: PathBuf,
    updated_at: i64,
    status: Status,
    #[serde(default)]
    history_mode: Mode,
    #[serde(default)]
    turns: Vec<Turn>,
}

impl Thread {
    fn same_snapshot(&self, other: &Self) -> bool {
        self.id == other.id
            && self.cwd == other.cwd
            && self.updated_at == other.updated_at
            && self.status == other.status
            && self.history_mode == other.history_mode
    }
}

#[derive(Deserialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "camelCase")]
enum Status {
    NotLoaded,
    Idle,
    Active,
    SystemError,
}

#[derive(Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
enum Mode {
    #[default]
    Legacy,
    Paginated,
}

#[derive(Deserialize)]
struct Turn {
    id: String,
    items: Vec<Item>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ItemPage<'a> {
    thread_id: &'a str,
    limit: usize,
    sort_direction: Direction,
    #[serde(skip_serializing_if = "Option::is_none")]
    cursor: Option<&'a str>,
}

#[derive(Serialize)]
#[serde(rename_all = "lowercase")]
enum Direction {
    Asc,
}

impl ReadRequest for ItemPage<'_> {
    type Response = Page;
    const METHOD: &'static str = "thread/items/list";
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Page {
    data: Vec<Row>,
    next_cursor: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Row {
    turn_id: String,
    item: Item,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
enum Item {
    UserMessage {
        id: String,
        content: Vec<Input>,
    },
    AgentMessage {
        id: String,
        text: String,
    },
    #[serde(other)]
    Other,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
enum Input {
    Text {
        text: String,
    },
    #[serde(other)]
    Other,
}

#[derive(Default)]
struct Messages {
    rows: Vec<SavedMessage>,
    seen: HashSet<(String, String)>,
    bytes: usize,
}

impl Messages {
    fn push(&mut self, turn: &str, item: Item) -> Result<(), ProbeError> {
        let (id, role, text) = match item {
            Item::UserMessage { id, content } => {
                let mut joined = String::new();
                for block in content {
                    let Input::Text { text } = block else {
                        return Err(ProbeError::Invalid);
                    };
                    if joined.len().saturating_add(text.len()) > MAX_TEXT {
                        return Err(ProbeError::Invalid);
                    }
                    joined.push_str(&text);
                }
                (id, SavedRole::User, joined)
            }
            Item::AgentMessage { id, text } => (id, SavedRole::Assistant, text),
            Item::Other => return Ok(()),
        };
        if !valid_key(turn) || !valid_key(&id) || !self.seen.insert((turn.to_owned(), id)) {
            return Err(ProbeError::Invalid);
        }
        if text.trim().is_empty() {
            return Ok(());
        }
        self.bytes = self.bytes.saturating_add(text.len());
        if text.len() > MAX_TEXT || self.rows.len() >= MAX_MESSAGES || self.bytes > MAX_BYTES {
            return Err(ProbeError::Invalid);
        }
        self.rows.push(SavedMessage { role, text });
        Ok(())
    }
}

fn valid_key(key: &str) -> bool {
    !key.is_empty() && key.len() <= MAX_KEY && !key.chars().any(char::is_control)
}
