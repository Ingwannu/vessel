//! The root conversation's visible Claude JSONL records. Provider subagent
//! transcripts, synthetic prompts and tool results are outside this view.

use std::path::{Path, PathBuf};

use serde::Deserialize;
use vessel_proto::HarnessSessionId;

use super::{MAX_MESSAGES, MAX_TEXT_BYTES, SavedMessage, SavedRole};

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum Record {
    User(Line),
    Assistant(Line),
    #[serde(other)]
    Other,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
#[expect(
    clippy::struct_excessive_bools,
    reason = "Claude writes independent flags in its persisted JSONL record"
)]
struct Line {
    session_id: Option<String>,
    cwd: Option<PathBuf>,
    #[serde(default)]
    is_sidechain: bool,
    #[serde(default)]
    is_meta: bool,
    #[serde(default)]
    is_synthetic: bool,
    #[serde(default)]
    is_compact_summary: bool,
    tool_use_result: Option<serde::de::IgnoredAny>,
    message: Message,
}

#[derive(Deserialize)]
struct Message {
    role: String,
    content: Content,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Content {
    Text(String),
    Blocks(Vec<Block>),
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum Block {
    Text {
        text: String,
    },
    ToolResult,
    #[serde(other)]
    Other,
}

pub(super) fn messages(
    data: &str,
    cwd: &Path,
    session: &HarnessSessionId,
) -> Option<Vec<SavedMessage>> {
    let mut found = Vec::new();
    for row in data.lines() {
        let (role, expected, line) = match serde_json::from_str(row).ok()? {
            Record::User(line) => (SavedRole::User, "user", line),
            Record::Assistant(line) => (SavedRole::Assistant, "assistant", line),
            Record::Other => continue,
        };
        if line.is_sidechain
            || line.is_meta
            || line.is_synthetic
            || line.is_compact_summary
            || line.tool_use_result.is_some()
        {
            continue;
        }
        if line.session_id.as_deref() != Some(session.as_str())
            || line.cwd.as_deref() != Some(cwd)
            || line.message.role != expected
        {
            return None;
        }
        let text = match line.message.content {
            Content::Text(text) => text,
            Content::Blocks(blocks) => {
                if role == SavedRole::User
                    && blocks
                        .iter()
                        .any(|block| matches!(block, Block::ToolResult))
                {
                    continue;
                }
                let mut text = String::new();
                for block in blocks {
                    if let Block::Text { text: part } = block {
                        text.push_str(&part);
                    }
                }
                text
            }
        };
        if text.trim().is_empty() {
            continue;
        }
        if text.len() > MAX_TEXT_BYTES || found.len() >= MAX_MESSAGES {
            return None;
        }
        found.push(SavedMessage { role, text });
    }
    Some(found)
}
