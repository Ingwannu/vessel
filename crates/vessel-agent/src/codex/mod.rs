//! Codex's app-server driver (ADR 0057; `docs/plans/agents-own-protocols.md`,
//! "Codex"). Slices 1 and 2 are built: a session starts a thread or
//! resumes one, its prompts are turns, their messages, reasoning, plans,
//! tool calls and tokens stream as events, a turn can be steered and
//! cancelled, Codex's approvals are permission requests and its questions
//! are questions, and the session's mode decides what it asks. The node
//! may select the driver from slice 2 (`vessel_harness::direct`). Listing
//! is slice 4's.
//!
//! Layout: `wire` reads and writes the JSON-RPC lines, `protocol` holds
//! the messages as types (checked against `schema/app-server.json` by
//! `contract`), `mapper` turns them into events, `mode` is the session's
//! mode option, `asks` holds what waits on a person, `session` runs the
//! loop.
//!
//! [Decision Log]
//! - Purpose: slice 0 fixes where this driver lives and what it is given,
//!   so its slices change this directory, its fake in the testkit and
//!   [`BUILT`], and no file another driver's worker edits.
//! - What it implements: the seam of `crate::drivers`, as the ACP driver
//!   (`crate::driver`) does: [`launch`] shapes the agent's command for one
//!   launch before it is spawned, [`run`] drives one session over the
//!   agent's process and [`history`] lists its conversations (spawning its
//!   own process, so a listing shapes its own command there).

mod asks;
mod mapper;
mod mode;
mod protocol;
mod read_probe;
mod saved_history;
mod session;
mod wire;

#[cfg(test)]
mod contract;

use std::path::Path;
use std::time::Duration;

use tokio::process::{ChildStdin, ChildStdout};
use tokio::sync::mpsc;
use vessel_proc::CommandSpec;
use vessel_proto::settings::AppendSystemPrompt;

use crate::error::AgentError;
use crate::handshake::AgentSetup;
use crate::history::{HistoryError, HistoryFrom, HistoryPage};
use crate::input::Command;
use crate::output::AgentOutput;

pub use saved_history::codex_saved_messages;

/// Whether this driver runs sessions: since slice 1. Whether the node
/// offers it is `vessel_harness::direct`'s `selectable`.
pub(crate) const BUILT: bool = true;

/// Settings captured at the physical launch. The app-server takes the
/// supplement over its thread protocol and never on the command line.
#[derive(Debug, Default)]
pub(crate) struct Launched {
    append_system_prompt: Option<AppendSystemPrompt>,
}

/// `command` shaped for one launch from `setup`, before it is spawned
/// (`AgentProcess::spawn_with`), and what the session keeps of it: the
/// identity for now.
///
/// # Errors
/// None yet; a launch this driver cannot make is refused here, before the
/// agent starts.
#[expect(
    clippy::unnecessary_wraps,
    reason = "the seam every direct driver implements; this one refuses nothing yet"
)]
pub(crate) fn launch(
    command: &CommandSpec,
    _setup: &AgentSetup,
    append_system_prompt: Option<AppendSystemPrompt>,
) -> Result<(CommandSpec, Launched), AgentError> {
    Ok((
        command.clone(),
        Launched {
            append_system_prompt,
        },
    ))
}

/// Drive one session over the agent's stdio until it ends, as
/// `crate::driver::run` does for ACP: apply `commands`, publish `outputs`
/// (its handshake's options and abilities first), end with
/// [`AgentOutput::Disconnected`]. `launched` lives as long as the session.
pub(crate) async fn run(
    stdin: ChildStdin,
    stdout: ChildStdout,
    commands: mpsc::Receiver<Command>,
    outputs: mpsc::Sender<AgentOutput>,
    setup: AgentSetup,
    launched: Launched,
) {
    session::run(stdin, stdout, commands, outputs, setup, launched).await;
}

/// One page of the agent's own conversations in `cwd` (all without), from
/// `from`, within `limit`, as `crate::history::history` does for ACP. Not
/// yet: `thread/list` is slice 4's, so this driver cannot list
/// (`unsupported`), as an ACP agent without `session/list` cannot.
///
/// # Errors
/// [`HistoryError::CannotList`], until slice 4.
#[expect(
    clippy::unused_async,
    reason = "slice 4's listing is async; this stands in for it until then"
)]
pub(crate) async fn history(
    _command: &CommandSpec,
    _cwd: Option<&Path>,
    _from: HistoryFrom,
    _limit: Duration,
) -> Result<HistoryPage, HistoryError> {
    Err(HistoryError::CannotList)
}
