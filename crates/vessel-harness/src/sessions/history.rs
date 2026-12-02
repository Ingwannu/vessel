//! Message-only reads of the original local provider transcript. These never
//! initialize a runner, load settings, ask for tools or resume a provider.

use std::fs::File;
use std::io::Read as _;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use vessel_proc::CommandSpec;
use vessel_proto::{HarnessKind, HarnessRef, HarnessSessionId};

use super::{SessionFilesError, check_no_links, check_relative, session_files};

mod claude;

const MAX_BYTES: u64 = 8 * 1024 * 1024;
const MAX_MESSAGES: usize = 2_000;
const MAX_TEXT_BYTES: usize = 64 * 1024;

/// Open Codex's native read transport in a node-owned scratch directory.
/// The bound account path is explicit. Interactive profile options and
/// credentials are kept out of the history helper's environment.
#[must_use]
pub fn codex_history_command(
    lookup: &crate::Lookup,
    env: &crate::HarnessEnv,
    account: &Path,
    scratch: &Path,
) -> Option<CommandSpec> {
    if !account.is_absolute() || !scratch.is_absolute() {
        return None;
    }
    let kind = HarnessKind::Codex;
    let direct = crate::direct(kind)?;
    let program = lookup.find(crate::harnesses::descriptor(kind).binary)?;
    let command = CommandSpec::new(program)
        .env_clear()
        .args(direct.args.iter())
        .env("CODEX_HOME", account)
        .env("HOME", env.user_home())
        .env("USERPROFILE", env.user_home())
        .cwd(scratch);
    let command = if let Some(path) = lookup.search_path() {
        command.env("PATH", path)
    } else {
        command
    };
    #[cfg(windows)]
    let command = if let Some(root) = std::env::var_os("SystemRoot") {
        command.env("SystemRoot", root)
    } else {
        command
    };
    Some(command)
}

/// The visible role of a saved text message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SavedRole {
    /// An operator input to the provider.
    User,
    /// The provider's visible response.
    Assistant,
}

/// Text from a provider transcript; no metadata, tool output or launch context.
#[derive(Debug, PartialEq, Eq)]
pub struct SavedMessage {
    /// The visible author role.
    pub role: SavedRole,
    /// The provider's message text.
    pub text: String,
}

/// Whether this harness has a reviewed saved-message reader.
#[must_use]
pub const fn supports_saved_messages(harness: &HarnessRef) -> bool {
    matches!(
        harness,
        HarnessRef::Known(HarnessKind::Codex | HarnessKind::ClaudeCode)
    )
}

/// Read the exact account's transcript under its resolved home. An unknown
/// format, identity mismatch, link, read failure or exceeded bound supplies
/// no history. No alternative account or working folder is searched.
#[must_use]
pub fn saved_messages(
    harness: &HarnessRef,
    home: &Path,
    cwd: &Path,
    session: &HarnessSessionId,
) -> Option<Vec<SavedMessage>> {
    if !supports_saved_messages(harness) {
        return None;
    }
    let available = match session_files(harness, home, cwd, session) {
        Ok(files) => Some(files.transcript().to_owned()),
        Err(SessionFilesError::NotFound { .. }) => None,
        Err(_) => return None,
    };
    let archived = if matches!(harness, HarnessRef::Known(HarnessKind::Codex)) {
        crate::harnesses::codex_archived_rollout(home, session).ok()?
    } else {
        None
    };
    let relative = available.xor(archived)?;
    check_relative(&relative).ok()?;
    check_no_links(home, &relative).ok()?;
    let file = File::open(home.join(&relative)).ok()?;
    if !file.metadata().ok()?.is_file() {
        return None;
    }
    let mut data = String::new();
    let bytes = file
        .take(MAX_BYTES.saturating_add(1))
        .read_to_string(&mut data)
        .ok()?;
    if u64::try_from(bytes).ok()? > MAX_BYTES || !data.ends_with('\n') {
        return None;
    }
    match harness {
        HarnessRef::Known(HarnessKind::Codex) => codex(&data, cwd, session),
        HarnessRef::Known(HarnessKind::ClaudeCode) => claude::messages(&data, cwd, session),
        HarnessRef::Known(HarnessKind::Gemini | HarnessKind::OpenCode) | HarnessRef::Added(_) => {
            None
        }
    }
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum CodexRecord {
    SessionMeta {
        payload: CodexMeta,
    },
    EventMsg {
        payload: CodexEvent,
    },
    #[serde(other)]
    Other,
}

#[derive(Deserialize)]
struct CodexMeta {
    id: String,
    cwd: PathBuf,
    history_mode: Option<String>,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum CodexEvent {
    UserMessage {
        message: String,
    },
    AgentMessage {
        message: String,
    },
    #[serde(other)]
    Other,
}

fn codex(data: &str, cwd: &Path, session: &HarnessSessionId) -> Option<Vec<SavedMessage>> {
    let mut records = data.lines();
    let CodexRecord::SessionMeta {
        payload:
            CodexMeta {
                id,
                cwd: saved,
                history_mode,
            },
    } = serde_json::from_str(records.next()?).ok()?
    else {
        return None;
    };
    if id != session.as_str() || saved != cwd || history_mode.is_some_and(|mode| mode != "legacy") {
        return None;
    }
    let mut messages = Vec::new();
    for line in records {
        let (role, text) = match serde_json::from_str(line).ok()? {
            CodexRecord::SessionMeta { .. } => return None,
            CodexRecord::EventMsg {
                payload: CodexEvent::UserMessage { message },
            } => (SavedRole::User, message),
            CodexRecord::EventMsg {
                payload: CodexEvent::AgentMessage { message },
            } => (SavedRole::Assistant, message),
            CodexRecord::EventMsg {
                payload: CodexEvent::Other,
            }
            | CodexRecord::Other => continue,
        };
        if text.trim().is_empty() {
            continue;
        }
        if text.len() > MAX_TEXT_BYTES || messages.len() >= MAX_MESSAGES {
            return None;
        }
        messages.push(SavedMessage { role, text });
    }
    Some(messages)
}
