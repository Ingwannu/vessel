//! Commands for projects, registered workspaces and Git worktrees.

use std::path::PathBuf;

use clap::{Subcommand, builder::TypedValueParser as _};
use vessel_proto::{NodeId, SessionTitle, WorkspaceId, registry::RegistryRevision};

/// Inspect or change canonical workspace records on the selected node.
#[derive(Debug, Subcommand)]
pub(crate) enum WorkspaceCommand {
    /// List registered workspaces.
    #[command(visible_alias = "ls")]
    List {
        /// Include background workspaces.
        #[arg(long)]
        background: bool,
        /// List archived workspaces instead of active workspaces.
        #[arg(long)]
        archived: bool,
    },
    /// Show the registered workspace, including its lifecycle and backing.
    Show {
        /// Exact workspace UUID from this node.
        workspace: WorkspaceId,
    },
    /// Find or open the workspace for a directory on the selected node.
    Open {
        /// Existing absolute directory on this node, or a home-relative path.
        path: PathBuf,
        /// Original node ID from `workspace list`.
        #[arg(long)]
        expected_node: NodeId,
    },
    /// Restore an archived workspace with an existing managed checkout.
    Restore {
        /// Exact workspace UUID from `workspace show`.
        workspace: WorkspaceId,
        /// Original node ID from `workspace show`.
        #[arg(long)]
        expected_node: NodeId,
        /// Archived revision from `workspace show`.
        #[arg(long, value_parser = clap::value_parser!(u64).map(RegistryRevision::from))]
        at_revision: RegistryRevision,
    },
    /// Set or clear the title of an active workspace.
    Rename {
        /// Exact workspace UUID from this node.
        workspace: WorkspaceId,
        /// Title to keep on the workspace.
        #[arg(required_unless_present = "reset", conflicts_with = "reset")]
        title: Option<SessionTitle>,
        /// Clear the title override.
        #[arg(long)]
        reset: bool,
    },
}

/// `vessel project …`. A project is named by its id, a unique prefix of
/// one, or its name.
#[derive(Debug, Subcommand)]
pub(crate) enum ProjectCommand {
    /// List the node's projects and the git it found.
    List,
    /// Add a folder on the node (inside a repository: its top level).
    Add {
        /// An absolute folder on the node.
        path: PathBuf,
        /// What to call it (default: the folder's name).
        #[arg(long)]
        name: Option<String>,
    },
    /// Clone a repository into a folder on the node, following its
    /// progress.
    Clone {
        /// `https://`, `ssh://`, `git://` or `user@host:path`.
        url: String,
        /// The absolute folder to clone into (it gets the repository's
        /// folder).
        parent: PathBuf,
        /// The new folder's name (default: the repository's).
        #[arg(long)]
        folder: Option<String>,
        /// Return once the clone started.
        #[arg(long)]
        no_wait: bool,
    },
    /// Start a new repository in an empty or new folder on the node.
    Init {
        /// An absolute folder on the node.
        path: PathBuf,
    },
    /// Forget a project; its files stay.
    Remove {
        /// The project.
        project: String,
    },
    /// Show what the project's `vessel.toml` would run in a new worktree,
    /// and the digest to approve it by.
    Commands {
        /// The project.
        project: String,
    },
    /// Approve the set of commands whose digest `commands` printed: it
    /// runs in new worktrees until the file changes.
    Approve {
        /// The project.
        project: String,
        /// The digest `vessel project commands` printed.
        digest: String,
        /// Withdraw the approval instead.
        #[arg(long)]
        withdraw: bool,
    },
}

/// `vessel worktree …`. A worktree is named by its id or a unique prefix.
#[derive(Debug, Subcommand)]
pub(crate) enum WorktreeCommand {
    /// List worktrees, or a project's.
    List {
        /// Only this project's.
        #[arg(long)]
        project: Option<String>,
    },
    /// Make a worktree and follow its setup.
    New {
        /// The project.
        project: String,
        /// The new branch's name (default: vessel/<8 hex>), or with
        /// `--existing` the branch to check out.
        #[arg(long)]
        branch: Option<String>,
        /// Check out `--branch` as it is.
        #[arg(long, requires = "branch", conflicts_with = "base")]
        existing: bool,
        /// Where the new branch starts (default: the project's default
        /// branch).
        #[arg(long)]
        base: Option<String>,
        /// Do not run the project's setup commands.
        #[arg(long)]
        skip_setup: bool,
        /// Return without following setup.
        #[arg(long)]
        no_wait: bool,
    },
    /// Print a worktree's setup output (`--follow` until setup ends).
    Output {
        /// The worktree.
        worktree: String,
        /// Keep printing until setup ends.
        #[arg(long)]
        follow: bool,
    },
    /// Run setup again, with the commands of the worktree's file as it is.
    Setup {
        /// The worktree.
        worktree: String,
    },
    /// Remove a worktree; one with work in it is kept unless told.
    Remove {
        /// The worktree.
        worktree: String,
        /// Keep a snapshot of its work first.
        #[arg(long, conflicts_with = "discard")]
        snapshot: bool,
        /// Remove it with its work.
        #[arg(long)]
        discard: bool,
    },
    /// List a project's snapshots.
    Snapshots {
        /// The project.
        project: String,
    },
}
