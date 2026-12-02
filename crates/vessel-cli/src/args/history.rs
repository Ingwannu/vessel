//! `vessel history` (protocol 17, ADR 0053): an agent's own conversations,
//! to import one.

use std::path::PathBuf;

use clap::Args;
use vessel_proto::history::GetAgentHistory;
use vessel_proto::{HarnessRef, ProfileName};

/// A ranked result is one bounded window. Leave room to raise the limit
/// without asking the node to replay previews for a full window by default.
pub(crate) const DEFAULT_SEARCH_LIMIT: u16 = 50;

/// `vessel history`'s arguments.
#[derive(Debug, Args)]
pub(crate) struct History {
    /// The agent: claude-code (or claude), codex, gemini, opencode, or an
    /// agent added on the node.
    pub(crate) harness: HarnessRef,
    /// Under this profile of the node (another account keeps other
    /// conversations); the harness's default when absent.
    #[arg(long)]
    pub(crate) profile: Option<ProfileName>,
    /// Only the conversations held in this folder on the node (relative:
    /// from here, for a node on this machine).
    #[arg(long)]
    pub(crate) cwd: Option<PathBuf>,
    /// Go on from an earlier listing's last line (`--more <cursor>`).
    #[arg(long)]
    pub(crate) more: Option<String>,
    /// Search conversation titles, folder names and available prompt previews.
    #[arg(long, value_name = "QUERY", conflicts_with = "more", value_parser = parse_search)]
    pub(crate) search: Option<String>,
    /// Number of ranked results to return (1 to 200, default 50).
    #[arg(long, requires = "search", value_parser = parse_limit)]
    pub(crate) limit: Option<u16>,
}

fn parse_search(text: &str) -> Result<String, String> {
    let query = text.trim();
    if query.is_empty() || query.len() > GetAgentHistory::MAX_QUERY_BYTES {
        return Err(format!(
            "enter a nonempty search of at most {} bytes",
            GetAgentHistory::MAX_QUERY_BYTES
        ));
    }
    Ok(query.to_owned())
}

fn parse_limit(text: &str) -> Result<u16, String> {
    text.parse()
        .ok()
        .filter(|limit| (1..=GetAgentHistory::MAX_LIMIT).contains(limit))
        .ok_or_else(|| format!("enter a number from 1 to {}", GetAgentHistory::MAX_LIMIT))
}
