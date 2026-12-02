//! What a workspace screen asks: one enum per subject, each variant
//! holding the wire's own request.

use vessel_app_view::connection::ConnectionContext;
use vessel_app_view::workspace::file_ticket::FileTicket;
use vessel_proto::forge::SearchRepositories;
use vessel_proto::registry::CreateProjectDirectory;
use vessel_proto::scripts::ScriptName;
use vessel_proto::workspace::directory_metadata::InspectDirectory;
use vessel_proto::workspace::host_folders::SuggestFolders;
use vessel_proto::workspace::panel_files::{DuplicateFileEntry, ObserveFile};
use vessel_proto::workspace::{
    AddProject, ApproveCommands, CloneProject, CreateDir, DeletePath, Discard, DropSnapshot, Fetch,
    FileVersion, FindFiles, GetChanges, GetFileDiff, GetProjectCommands, InitProject, ListDir,
    ListWorktrees, Pull, Push, ReadFile, ReadLog, RelPath, RemoveWorktree, RenameBranch,
    RenamePath, SearchFiles, Stage, StashChanges, Switch, Unstage, WorkspaceRoot,
};
use vessel_proto::{NodeId, ProjectId, SessionId, TerminalId, WorktreeId};

use super::StartAsk;

/// What a workspace screen asks of a machine.
#[derive(Debug)]
pub enum Ask {
    /// Registry inspection, opening by directory, or revision-aware restore.
    Directory(super::directory::Ask),
    /// The shown chat's Background work, resolved only on its admission.
    Background(super::background::Ask),
    /// Correlated backing-entity actions from workspace tabs.
    Layout(super::layout::Ask),
    /// About its projects.
    Project(ProjectAsk),
    /// An Add Project query or submission fixed to the selected admission.
    ProjectFlow {
        /// The original online machine's admission.
        host: ConnectionContext,
        /// The project request.
        ask: ProjectAsk,
    },
    /// The selected session's script definitions and retained runs.
    Scripts(ScriptRead),
    /// Act on a person-selected script in the session's checkout.
    ChangeScript(ScriptChange),
    /// About worktrees and snapshots.
    Worktree(WorktreeAsk),
    /// About a root's git.
    Git(GitAsk),
    /// About a root's files.
    File(FileAsk),
    /// A session started in a new worktree, walked to its end.
    Start(Box<StartAsk>),
    /// `session.get`: where a session runs (the code panel's root).
    Session(SessionId),
    /// A session's pull request (`pr.get`, `pr.open`).
    Pull(super::PullAsk),
    /// `workspace.list`: each workspace and its diff stat (ADR 0120).
    Workspaces(vessel_proto::registry::ListWorkspaces),
}

/// Correlates one panel request without giving it any layout authority.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ScriptRequestId(u64);

impl ScriptRequestId {
    /// Tickets only identify currently outstanding reads during this window.
    #[must_use]
    pub const fn next(self) -> Self {
        Self(self.0.wrapping_add(1))
    }
}

/// A read in the session's checkout, never a directory supplied by the UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScriptRead {
    /// Identifies the exact outstanding panel read.
    pub id: ScriptRequestId,
    /// The node resolves this to its project or worktree.
    pub session: SessionId,
    /// Bind the observation to the physical node when the fleet knows it.
    pub node: Option<NodeId>,
}

/// A person-selected operation against a displayed row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScriptChange {
    /// Correlates the outcome after navigation or a rejected enqueue.
    pub id: ScriptRequestId,
    /// The exact node that supplied the configuration.
    pub node: NodeId,
    /// The node resolves the selected session's checkout.
    pub session: SessionId,
    /// The exact definition or observed run the person picked.
    pub action: ScriptAction,
}

/// A selection from a script's available controls.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScriptAction {
    /// Start the current configured definition, after node approval checks.
    Run(ScriptName),
    /// Restart the exact live run still covered by its approval.
    Restart(TerminalId),
    /// Request shutdown of this exact run and keep its output.
    Stop(TerminalId),
}

/// Correlates one Add Project action across the app and Link, outside the wire.
#[derive(Debug, Clone, Copy, Default, Hash, PartialEq, Eq)]
pub struct ProjectFlowTicket(u64);

impl ProjectFlowTicket {
    /// Advance the window's Add Project request sequence.
    #[must_use]
    pub const fn next(self) -> Self {
        Self(self.0.wrapping_add(1))
    }
}

/// The project asks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProjectAsk {
    /// `project.list`; then each project being cloned is followed.
    List,
    /// `project.add`.
    Add(AddProject, ProjectFlowTicket),
    /// `project.clone`; followed until the clone ends.
    Clone(CloneProject, ProjectFlowTicket),
    /// `project.init`.
    Init(InitProject),
    /// `project.remove`.
    Remove(ProjectId),
    /// `project.commands`.
    Commands(GetProjectCommands),
    /// `project.approve` (or withdraw).
    Approve(ApproveCommands),
    /// `folder.suggest` (ADR 0112): Add project's folders from the home.
    SuggestFolders(SuggestFolders, ProjectFlowTicket),
    /// `project.icon` (ADR 0112).
    Icon(ProjectId),
    /// `project.create_directory` (ADR 0113): Add project's New directory.
    CreateDirectory {
        /// Original selected connection, including its admission epoch.
        context: ConnectionContext,
        /// Exact submission in the Add project sheet.
        ticket: FileTicket,
        /// The typed empty-directory request.
        ask: CreateProjectDirectory,
    },
    /// `forge.repos` (ADR 0088): Add project's GitHub repositories.
    SearchRepositories(SearchRepositories, ProjectFlowTicket),
}

/// The worktree asks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorktreeAsk {
    /// `worktree.list`.
    List(ListWorktrees),
    /// `worktree.snapshots`.
    Snapshots(ProjectId),
    /// `worktree.drop_snapshot`.
    DropSnapshot(DropSnapshot),
    /// `worktree.setup`.
    RunSetup(WorktreeId),
    /// `worktree.remove`.
    Remove(RemoveWorktree),
}

/// The git asks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GitAsk {
    /// `git.status`.
    Status(WorkspaceRoot),
    /// `git.changes`.
    Changes(GetChanges),
    /// `git.diff`, a page of one file's hunks.
    Diff(GetFileDiff),
    /// `git.branches`.
    Branches(WorkspaceRoot),
    /// `git.log`.
    Log(ReadLog),
    /// `git.stashes`.
    Stashes(WorkspaceRoot),
    /// A git write.
    Write(GitWrite),
}

/// The file asks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileAsk {
    /// `file.list`.
    List(ListDir),
    /// `file.read`.
    Read(ReadFile),
    /// A guarded save (`file.write`, then `file.read` once on a conflict).
    Save(Save),
    /// `file.find`.
    Find(FindFiles),
    /// `file.grep`.
    Grep(SearchFiles),
    /// `file.create_dir`, `file.rename`, `file.delete`, or a new file.
    Path(PathChange),
    /// `file.observe` (protocol 27, ADR 0105): the shown file's next state.
    Observe(ObserveFile),
    /// `file.duplicate` (protocol 27, ADR 0105): a copy beside an entry.
    Duplicate(DuplicateFileEntry),
    /// `file.inspect` (protocol 27, ADR 0105): a folder's entries with when
    /// each last changed and its size, for the tree's Modified and Size
    /// orders.
    Inspect(InspectDirectory),
    /// `file.read_bytes`, page by page (protocol 27): an image's bytes for
    /// the Files tab's image panel (F-F40), kept in memory.
    Image(ReadImage),
}

/// An image of a root to draw.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadImage {
    /// The root.
    pub root: WorkspaceRoot,
    /// The file.
    pub path: RelPath,
}

/// A git write (`git.stage` to `git.stash`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GitWrite {
    /// Stage paths.
    Stage(Stage),
    /// Unstage paths.
    Unstage(Unstage),
    /// Discard changes.
    Discard(Discard),
    /// Commit.
    Commit(vessel_proto::workspace::Commit),
    /// Fetch.
    Fetch(Fetch),
    /// Push.
    Push(Push),
    /// Pull, fast-forward only.
    Pull(Pull),
    /// Switch or create a branch.
    Switch(Switch),
    /// Rename the current branch.
    RenameBranch(RenameBranch),
    /// Save, apply, pop or drop a stash entry.
    Stash(StashChanges),
}

impl GitWrite {
    /// The root it changes.
    #[must_use]
    pub const fn root(&self) -> &WorkspaceRoot {
        match self {
            Self::Stage(Stage { root, .. })
            | Self::Unstage(Unstage { root, .. })
            | Self::Discard(Discard { root, .. })
            | Self::Commit(vessel_proto::workspace::Commit { root, .. })
            | Self::Fetch(Fetch { root, .. })
            | Self::Push(Push { root, .. })
            | Self::Pull(Pull { root })
            | Self::Switch(Switch { root, .. })
            | Self::RenameBranch(RenameBranch { root, .. })
            | Self::Stash(StashChanges { root, .. }) => root,
        }
    }
}

/// A save of an edited file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Save {
    /// The root.
    pub root: WorkspaceRoot,
    /// The file.
    pub path: RelPath,
    /// The text to write.
    pub text: String,
    /// The version the edit started from; `None` is the person's
    /// Overwrite.
    pub base: Option<FileVersion>,
}

/// A path made, renamed or deleted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PathChange {
    /// Make a folder.
    CreateDir(CreateDir),
    /// Rename or move, never over an existing path.
    Rename(RenamePath),
    /// Delete.
    Delete(DeletePath),
    /// Create an empty file (a write that expects nothing there).
    CreateFile {
        /// The root.
        root: WorkspaceRoot,
        /// The new file.
        path: RelPath,
    },
}
