//! What the node answered a workspace ask, with what was asked, and the
//! answer an ask gets when it could not be sent at all.

use vessel_app_view::workspace::file_panels::DownloadFailure;
use vessel_app_view::workspace::problem::Problem;
use vessel_app_view::workspace::save::Saved;
use vessel_proto::forge::RepositoryList;
use vessel_proto::scripts::{ScriptList, ScriptRunOutcome};
use vessel_proto::workspace::directory_metadata::{InspectDirectory, InspectedDirectory};
use vessel_proto::workspace::host_folders::{FolderSuggestions, IconImage};
use vessel_proto::workspace::panel_files::{
    DuplicateFileEntry, DuplicatedFileEntry, ObserveFile, ObservedFile,
};
use vessel_proto::workspace::{
    BranchList, CommandsDigest, CommitOutcome, CommitPage, DiffSummary, DirListing, DropSnapshot,
    FetchOutcome, FileDiff, FileRead, FindFiles, FoundFiles, GetChanges, GetFileDiff, GitStatus,
    GrepResult, ListDir, ProjectCommands, ProjectInfo, ProjectList, PullOutcome, PushOutcome,
    ReadFile, ReadLog, RelPath, RemoveWorktree, RemoveWorktreeOutcome, RenameOutcome, SearchFiles,
    SnapshotList, StashList, StashOutcome, SwitchOutcome, WorkspaceRoot, WorktreeInfo,
    WorktreeList,
};
use vessel_proto::{ProjectId, SessionId, SessionInfo, WorktreeId};

use super::{
    Ask, GitAsk, GitWrite, ImageBytes, PathChange, ProjectAsk, ProjectFlowTicket, ReadImage,
    ScriptChange, ScriptRead, StartEnded, StartKey,
};

mod file;
mod worktrees;

/// What a git write answered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GitWritten {
    /// Stage, unstage, discard: the status after.
    Status(GitStatus),
    /// A commit, or its refusal.
    Commit(CommitOutcome),
    /// A fetch, or its refusal.
    Fetch(FetchOutcome),
    /// A push, or its refusal.
    Push(PushOutcome),
    /// A pull, or its refusal.
    Pull(PullOutcome),
    /// A switch, or its refusal.
    Switch(SwitchOutcome),
    /// A rename, or its refusal.
    Rename(RenameOutcome),
    /// A stash action, or its refusal.
    Stash(StashOutcome),
}

/// What the node answered a workspace ask, with what was asked.
#[derive(Debug)]
pub enum Answer {
    /// Registry navigation or a positively acknowledged lifecycle operation.
    Directory(super::directory::Answer),
    /// The shown chat's Background work list or refusal.
    Background(super::background::Answer),
    /// Correlated backing-entity action result.
    Layout(super::layout::Answer),
    /// The machine's projects.
    Projects(Result<ProjectList, Problem>),
    /// The result of an exact empty-directory submission.
    DirectoryCreated {
        /// Original selected connection.
        context: vessel_app_view::connection::ConnectionContext,
        /// The Add project submission that sent it.
        ticket: vessel_app_view::workspace::file_ticket::FileTicket,
        /// The registered project or the original refusal.
        result: Result<ProjectInfo, Problem>,
    },
    /// The selected checkout's scripts and runs, or why the list failed.
    Scripts {
        /// Correlates this reply with the panel's outstanding read.
        ask: ScriptRead,
        /// The node's approved configuration projection and run observations.
        result: Result<Box<ScriptList>, Problem>,
    },
    /// The person-selected operation's node acknowledgement or failure.
    ScriptChanged {
        /// Exact mutation that settled.
        ask: ScriptChange,
        /// What the node admitted or refused.
        result: Result<ScriptChangeReceipt, Problem>,
    },
    /// A project as it is now (a clone's progress, or its end).
    Project(ProjectInfo),
    /// A clone's progress could no longer be read from its original node.
    CloneWatchFailed {
        /// The clone that was being observed.
        project: ProjectId,
        /// Why its watcher stopped.
        problem: Problem,
    },
    /// Add project's folders for what was typed (ADR 0112).
    Folders {
        /// The page request that owns these results.
        ticket: ProjectFlowTicket,
        /// The query asked.
        query: String,
        /// The folders, or why not.
        result: Result<FolderSuggestions, Problem>,
    },
    /// Add project's GitHub repositories for what was typed (ADR 0088).
    Repositories {
        /// The page request that owns these results.
        ticket: ProjectFlowTicket,
        /// The query asked.
        query: String,
        /// The repositories, or why not.
        result: Result<RepositoryList, Problem>,
    },
    /// A project's own icon, or none (ADR 0112).
    Icon {
        /// Which project.
        project: ProjectId,
        /// The icon, or why not.
        result: Result<Option<IconImage>, Problem>,
    },
    /// A project added, cloned or started (or why not).
    Took {
        /// The Add Project submission, if the call was made from the sheet.
        ticket: Option<ProjectFlowTicket>,
        /// Which form asked.
        form: Form,
        /// The project.
        result: Result<ProjectInfo, Problem>,
    },
    /// A project forgotten (or why not).
    Forgot {
        /// Which.
        project: ProjectId,
        /// Done, or why not.
        result: Result<(), Problem>,
    },
    /// A project's commands, read or approved.
    Commands {
        /// Which project.
        project: ProjectId,
        /// The set asked for, when approving.
        approved: Option<(CommandsDigest, bool)>,
        /// The commands.
        result: Result<ProjectCommands, Problem>,
    },
    /// Worktrees.
    Worktrees {
        /// The project asked for, if one.
        project: Option<ProjectId>,
        /// The list.
        result: Result<WorktreeList, Problem>,
    },
    /// A project's snapshots.
    Snapshots {
        /// Which project.
        project: ProjectId,
        /// The list.
        result: Result<SnapshotList, Problem>,
    },
    /// A snapshot dropped.
    Dropped {
        /// Which.
        ask: DropSnapshot,
        /// Done, or why not.
        result: Result<(), Problem>,
    },
    /// Setup started again.
    SetupStarted {
        /// Which worktree.
        worktree: WorktreeId,
        /// It, as it is now.
        result: Result<WorktreeInfo, Problem>,
    },
    /// A worktree removed, or kept with its reasons.
    Removed {
        /// What was asked.
        ask: RemoveWorktree,
        /// The outcome.
        result: Result<RemoveWorktreeOutcome, Problem>,
    },
    /// A root's status.
    Status {
        /// Which root.
        root: WorkspaceRoot,
        /// It.
        result: Result<GitStatus, Problem>,
    },
    /// The files a comparison changes.
    Changes {
        /// What was asked.
        ask: GetChanges,
        /// The summary.
        result: Result<DiffSummary, Problem>,
    },
    /// A page of a file's diff.
    Diff {
        /// What was asked.
        ask: GetFileDiff,
        /// The page.
        result: Result<FileDiff, Problem>,
    },
    /// Branches.
    Branches {
        /// Which root.
        root: WorkspaceRoot,
        /// The list.
        result: Result<BranchList, Problem>,
    },
    /// A page of the log.
    Log {
        /// What was asked.
        ask: ReadLog,
        /// The page.
        result: Result<CommitPage, Problem>,
    },
    /// The stash.
    Stashes {
        /// Which root.
        root: WorkspaceRoot,
        /// The list.
        result: Result<StashList, Problem>,
    },
    /// A git write's answer.
    Git {
        /// What was asked.
        write: GitWrite,
        /// The outcome, a refusal included.
        result: Result<GitWritten, Problem>,
    },
    /// A folder's entries.
    Listed {
        /// What was asked.
        ask: ListDir,
        /// The entries.
        result: Result<DirListing, Problem>,
    },
    /// A page of a file.
    Read {
        /// What was asked.
        ask: ReadFile,
        /// The page.
        result: Result<FileRead, Problem>,
    },
    /// A save's outcome.
    Saved {
        /// The root.
        root: WorkspaceRoot,
        /// The file.
        path: RelPath,
        /// What it came to.
        saved: Saved,
    },
    /// Files found by name.
    Found {
        /// What was asked.
        ask: FindFiles,
        /// The matches.
        result: Result<FoundFiles, Problem>,
    },
    /// Lines found in files.
    Grepped {
        /// What was asked.
        ask: SearchFiles,
        /// The matches.
        result: Result<GrepResult, Problem>,
    },
    /// A path made, renamed or deleted.
    PathChanged {
        /// What was asked.
        change: PathChange,
        /// Done, or why not.
        result: Result<(), Problem>,
    },
    /// A shown file's state, after a change or the node's heartbeat.
    Observed {
        /// What was asked.
        ask: ObserveFile,
        /// The state, or why not.
        result: Result<ObservedFile, Problem>,
    },
    /// An entry duplicated.
    Duplicated {
        /// What was asked.
        ask: DuplicateFileEntry,
        /// The copy, or why not.
        result: Result<DuplicatedFileEntry, Problem>,
    },
    /// A folder's entries with their times and sizes.
    Inspected {
        /// What was asked.
        ask: InspectDirectory,
        /// The facts, or why not.
        result: Result<InspectedDirectory, Problem>,
    },
    /// An image's bytes arrived.
    ImageRead {
        /// What was asked.
        ask: ReadImage,
        /// The whole version, or why not.
        result: Result<ImageBytes, DownloadFailure>,
    },
    /// A step of a start.
    Start {
        /// Which start.
        key: StartKey,
        /// The step.
        step: vessel_app_view::workspace::start::Step,
    },
    /// A start's end.
    StartEnded {
        /// Which start.
        key: StartKey,
        /// How it ended.
        ended: StartEnded,
    },
    /// Where a session runs.
    Session {
        /// Which.
        session: SessionId,
        /// It (boxed: a session's info is large beside the other answers).
        result: Result<Box<SessionInfo>, Problem>,
    },
    /// A session's pull request.
    Pull(super::PullAnswer),
    /// `workspace.list`: each workspace and its diff stat (ADR 0120).
    Workspaces(Result<Vec<vessel_proto::registry::ServedWorkspace>, Problem>),
}

/// The acknowledged result of a script action.
#[derive(Debug)]
pub enum ScriptChangeReceipt {
    /// The node admitted or refused a run.
    Run(Box<ScriptRunOutcome>),
    /// The node requested shutdown. A subsequent read observes exit.
    Stopping,
}

/// Which form added a project.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Form {
    /// Add a folder.
    Folder,
    /// Clone a repository.
    Clone,
    /// Start a new project.
    New,
    /// A new empty directory (ADR 0113).
    Directory,
}

impl Ask {
    /// The answer this ask gets when it did not reach the machine
    /// (`problem`: why), as each screen expects it: its key in it, so
    /// what waits on that key settles (the app's ask the link did not
    /// take, `Problem::Unsent`).
    #[must_use]
    pub fn refused(self, problem: &Problem) -> Answer {
        refused(self, problem)
    }
}

/// The answer an ask gets when it could not be sent at all.
pub(super) fn refused(ask: Ask, problem: &Problem) -> Answer {
    match ask {
        Ask::Directory(ask) => Answer::Directory(ask.refused(problem.clone())),
        Ask::Background(ask) => Answer::Background(ask.refused(problem)),
        Ask::Layout(ask) => Answer::Layout(ask.refused(match problem {
            Problem::Unsent => vessel_app_view::layout::RenameProblem::Busy,
            Problem::Node { code, .. } => vessel_app_view::layout::RenameProblem::Node(*code),
            Problem::Older => {
                vessel_app_view::layout::RenameProblem::Node(vessel_proto::ErrorCode::Unsupported)
            }
            Problem::Gone(_) => vessel_app_view::layout::RenameProblem::Offline,
        })),
        Ask::Project(ask) | Ask::ProjectFlow { ask, .. } => project_refused(ask, problem),
        Ask::Scripts(ask) => Answer::Scripts {
            ask,
            result: no(problem),
        },
        Ask::ChangeScript(ask) => Answer::ScriptChanged {
            ask,
            result: no(problem),
        },
        Ask::Worktree(ask) => worktrees::refused(ask, problem),
        Ask::Git(ask) => git_refused(ask, problem),
        Ask::File(ask) => file::file_refused(ask, problem),
        Ask::Start(start) => Answer::StartEnded {
            key: start.key,
            ended: StartEnded::Failed(problem.clone()),
        },
        Ask::Session(session) => Answer::Session {
            session,
            result: no(problem),
        },
        Ask::Pull(ask) => Answer::Pull(super::pulls::refused(ask, problem)),
        Ask::Workspaces(_) => Answer::Workspaces(no(problem)),
    }
}

fn project_refused(ask: ProjectAsk, problem: &Problem) -> Answer {
    match ask {
        ProjectAsk::List => Answer::Projects(no(problem)),
        ProjectAsk::Add(_, ticket) => took_failed(Form::Folder, Some(ticket), problem),
        ProjectAsk::Clone(_, ticket) => took_failed(Form::Clone, Some(ticket), problem),
        ProjectAsk::Init(_) => took_failed(Form::New, None, problem),
        ProjectAsk::Remove(project) => Answer::Forgot {
            project,
            result: no(problem),
        },
        ProjectAsk::Commands(ask) => Answer::Commands {
            project: ask.project,
            approved: None,
            result: no(problem),
        },
        ProjectAsk::Approve(ask) => Answer::Commands {
            project: ask.project,
            approved: Some((ask.digest, ask.approved)),
            result: no(problem),
        },
        ProjectAsk::SuggestFolders(ask, ticket) => Answer::Folders {
            ticket,
            query: ask.query.as_str().to_owned(),
            result: no(problem),
        },
        ProjectAsk::SearchRepositories(ask, ticket) => Answer::Repositories {
            ticket,
            query: ask.query.as_str().to_owned(),
            result: no(problem),
        },
        ProjectAsk::Icon(project) => Answer::Icon {
            project,
            result: no(problem),
        },
        ProjectAsk::CreateDirectory {
            context, ticket, ..
        } => Answer::DirectoryCreated {
            context,
            ticket,
            result: no(problem),
        },
    }
}

fn git_refused(ask: GitAsk, problem: &Problem) -> Answer {
    match ask {
        GitAsk::Status(root) => Answer::Status {
            root,
            result: no(problem),
        },
        GitAsk::Changes(ask) => Answer::Changes {
            ask,
            result: no(problem),
        },
        GitAsk::Diff(ask) => Answer::Diff {
            ask,
            result: no(problem),
        },
        GitAsk::Branches(root) => Answer::Branches {
            root,
            result: no(problem),
        },
        GitAsk::Log(ask) => Answer::Log {
            ask,
            result: no(problem),
        },
        GitAsk::Stashes(root) => Answer::Stashes {
            root,
            result: no(problem),
        },
        GitAsk::Write(write) => Answer::Git {
            write,
            result: no(problem),
        },
    }
}

/// An error result of any type, for [`refused`].
pub(super) fn no<T>(problem: &Problem) -> Result<T, Problem> {
    Err(problem.clone())
}

fn took_failed(form: Form, ticket: Option<ProjectFlowTicket>, problem: &Problem) -> Answer {
    Answer::Took {
        ticket,
        form,
        result: no(problem),
    }
}
