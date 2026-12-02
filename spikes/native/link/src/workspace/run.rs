//! Each ask run to its answer, on its own task.

use vessel_app_view::workspace::problem::Problem;
use vessel_app_view::workspace::projects::is_cloning;
use vessel_app_view::workspace::save::save_text;
use vessel_client::NodeClient;
use vessel_proto::workspace::host_folders::GetProjectIcon;
use vessel_proto::workspace::{
    GetStatus, ListBranches, ListProjects, ListSnapshots, ListStashes, ProjectInfo, ReadFile,
    RemoveProject, RunSetup, WriteExpect, WriteFile,
};

use super::calls::{call, file_problem};
use super::{
    Answer, Ask, FileAsk, Form, GitAsk, GitWrite, GitWritten, Hub, PathChange, ProjectAsk,
    ProjectFlowTicket, Reply, Save, WorktreeAsk, follow,
};

/// Run one ask to its answer.
pub(super) async fn run(hub: &Hub, client: &NodeClient, reply: &Reply, ask: Ask) {
    let answer = match ask {
        Ask::Directory(ask) => Answer::Directory(ask.refused(Problem::Unsent)),
        Ask::Background(ask) => Answer::Background(ask.refused(&Problem::Unsent)),
        Ask::Layout(ask) => Answer::Layout(super::layout::run(client, ask).await),
        Ask::Project(ask) | Ask::ProjectFlow { ask, .. } => project(hub, client, reply, ask).await,
        Ask::Scripts(ask) => super::scripts::list(client, ask).await,
        Ask::ChangeScript(ask) => super::scripts::change(client, ask).await,
        Ask::Worktree(ask) => worktree(client, ask).await,
        Ask::Git(ask) => git_ask(client, ask).await,
        Ask::File(ask) => file(client, ask).await,
        Ask::Start(start) => Answer::StartEnded {
            key: start.key,
            ended: super::StartEnded::Refused(vessel_app_view::creation::Failure::Unsupported),
        },
        Ask::Pull(ask) => Answer::Pull(super::pulls::run(client, ask).await),
        Ask::Workspaces(list) => Answer::Workspaces(call(client, list).await),
        Ask::Session(session) => Answer::Session {
            session,
            result: call(client, vessel_proto::GetSession { session })
                .await
                .map(Box::new),
        },
    };
    // Publish the accepted mutation before the first watch result can arrive.
    let cloning = if let Answer::Took {
        form: Form::Clone,
        result: Ok(project),
        ..
    } = &answer
        && is_cloning(project)
    {
        Some(project.clone())
    } else {
        None
    };
    reply.send(answer).await;
    if let Some(project) = cloning {
        follow::clone_of(hub, client, reply, project);
    }
}

async fn project(hub: &Hub, client: &NodeClient, reply: &Reply, ask: ProjectAsk) -> Answer {
    match ask {
        ProjectAsk::List => {
            let result = call(client, ListProjects {}).await;
            if let Ok(list) = &result {
                for cloning in list.projects.iter().filter(|project| is_cloning(project)) {
                    follow::clone_of(hub, client, reply, cloning.clone());
                }
            }
            Answer::Projects(result)
        }
        ProjectAsk::Add(ask, ticket) => took(Form::Folder, Some(ticket), call(client, ask).await),
        ProjectAsk::Clone(ask, ticket) => took(Form::Clone, Some(ticket), call(client, ask).await),
        ProjectAsk::Init(ask) => took(Form::New, None, call(client, ask).await),
        ProjectAsk::Remove(project) => Answer::Forgot {
            project,
            result: call(client, RemoveProject { project }).await.map(drop),
        },
        ProjectAsk::Commands(ask) => Answer::Commands {
            project: ask.project,
            approved: None,
            result: call(client, ask).await,
        },
        ProjectAsk::Approve(ask) => Answer::Commands {
            project: ask.project,
            approved: Some((ask.digest.clone(), ask.approved)),
            result: call(client, ask).await,
        },
        ProjectAsk::SuggestFolders(ask, ticket) => Answer::Folders {
            ticket,
            query: ask.query.as_str().to_owned(),
            result: call(client, ask).await,
        },
        ProjectAsk::SearchRepositories(ask, ticket) => Answer::Repositories {
            ticket,
            query: ask.query.as_str().to_owned(),
            result: call(client, ask).await,
        },
        ProjectAsk::Icon(project) => Answer::Icon {
            project,
            result: call(client, GetProjectIcon { project })
                .await
                .map(|icon| icon.icon),
        },
        ProjectAsk::CreateDirectory {
            context, ticket, ..
        } => Answer::DirectoryCreated {
            context,
            ticket,
            result: Err(Problem::Unsent),
        },
    }
}

async fn worktree(client: &NodeClient, ask: WorktreeAsk) -> Answer {
    match ask {
        WorktreeAsk::List(ask) => Answer::Worktrees {
            project: ask.project,
            result: call(client, ask).await,
        },
        WorktreeAsk::Snapshots(project) => Answer::Snapshots {
            project,
            result: call(client, ListSnapshots { project }).await,
        },
        WorktreeAsk::DropSnapshot(ask) => Answer::Dropped {
            result: call(client, ask.clone()).await.map(drop),
            ask,
        },
        WorktreeAsk::RunSetup(worktree) => Answer::SetupStarted {
            worktree,
            result: call(client, RunSetup { worktree }).await,
        },
        WorktreeAsk::Remove(ask) => Answer::Removed {
            result: call(client, ask.clone()).await,
            ask,
        },
    }
}

async fn git_ask(client: &NodeClient, ask: GitAsk) -> Answer {
    match ask {
        GitAsk::Status(root) => Answer::Status {
            root,
            result: call(client, GetStatus { root }).await,
        },
        GitAsk::Changes(ask) => Answer::Changes {
            result: call(client, ask.clone()).await,
            ask,
        },
        GitAsk::Diff(ask) => Answer::Diff {
            result: call(client, ask.clone()).await,
            ask,
        },
        GitAsk::Branches(root) => Answer::Branches {
            root,
            result: call(client, ListBranches { root }).await,
        },
        GitAsk::Log(ask) => Answer::Log {
            result: call(client, ask.clone()).await,
            ask,
        },
        GitAsk::Stashes(root) => Answer::Stashes {
            root,
            result: call(client, ListStashes { root }).await,
        },
        GitAsk::Write(write) => Answer::Git {
            result: git(client, write.clone()).await,
            write,
        },
    }
}

async fn file(client: &NodeClient, ask: FileAsk) -> Answer {
    match ask {
        FileAsk::List(ask) => Answer::Listed {
            result: call(client, ask.clone()).await,
            ask,
        },
        FileAsk::Read(ask) => Answer::Read {
            result: call(client, ask.clone()).await,
            ask,
        },
        FileAsk::Save(save) => saved(client, save).await,
        FileAsk::Find(ask) => Answer::Found {
            result: call(client, ask.clone()).await,
            ask,
        },
        FileAsk::Grep(ask) => Answer::Grepped {
            result: call(client, ask.clone()).await,
            ask,
        },
        FileAsk::Path(change) => Answer::PathChanged {
            result: path_change(client, change.clone()).await,
            change,
        },
        FileAsk::Observe(ask) => Answer::Observed {
            result: client
                .observe_workspace_file(ask.clone())
                .await
                .map_err(|error| file_problem(&error)),
            ask,
        },
        FileAsk::Duplicate(ask) => Answer::Duplicated {
            result: client
                .duplicate_workspace_entry(ask.clone())
                .await
                .map_err(|error| file_problem(&error)),
            ask,
        },
        FileAsk::Inspect(ask) => Answer::Inspected {
            result: client
                .inspect_workspace_directory(ask.clone())
                .await
                .map_err(|error| file_problem(&error)),
            ask,
        },
        FileAsk::Image(ask) => Answer::ImageRead {
            result: super::image_bytes::fetch(client, &ask).await,
            ask,
        },
    }
}

/// A guarded save, at most one write.
async fn saved(client: &NodeClient, save: Save) -> Answer {
    let saved = save_text(
        |expect, text| {
            call(
                client,
                WriteFile {
                    root: save.root,
                    path: save.path.clone(),
                    text,
                    expect,
                },
            )
        },
        || {
            call(
                client,
                ReadFile {
                    root: save.root,
                    path: save.path.clone(),
                    offset: 0,
                    limit: None,
                },
            )
        },
        save.text,
        save.base.as_ref(),
    )
    .await;
    Answer::Saved {
        root: save.root,
        path: save.path,
        saved,
    }
}

/// A project mutation's initial reply.
fn took(
    form: Form,
    ticket: Option<ProjectFlowTicket>,
    result: Result<ProjectInfo, Problem>,
) -> Answer {
    Answer::Took {
        form,
        ticket,
        result,
    }
}

async fn git(client: &NodeClient, write: GitWrite) -> Result<GitWritten, Problem> {
    Ok(match write {
        GitWrite::Stage(ask) => GitWritten::Status(call(client, ask).await?),
        GitWrite::Unstage(ask) => GitWritten::Status(call(client, ask).await?),
        GitWrite::Discard(ask) => GitWritten::Status(call(client, ask).await?),
        GitWrite::Commit(ask) => GitWritten::Commit(call(client, ask).await?),
        GitWrite::Fetch(ask) => GitWritten::Fetch(call(client, ask).await?),
        GitWrite::Push(ask) => GitWritten::Push(call(client, ask).await?),
        GitWrite::Pull(ask) => GitWritten::Pull(call(client, ask).await?),
        GitWrite::Switch(ask) => GitWritten::Switch(call(client, ask).await?),
        GitWrite::RenameBranch(ask) => GitWritten::Rename(call(client, ask).await?),
        GitWrite::Stash(ask) => GitWritten::Stash(call(client, ask).await?),
    })
}

async fn path_change(client: &NodeClient, change: PathChange) -> Result<(), Problem> {
    match change {
        PathChange::CreateDir(ask) => call(client, ask).await.map(drop),
        PathChange::Rename(ask) => call(client, ask).await.map(drop),
        PathChange::Delete(ask) => call(client, ask).await.map(drop),
        PathChange::CreateFile { root, path } => call(
            client,
            WriteFile {
                root,
                path,
                text: String::new(),
                expect: WriteExpect::Absent,
            },
        )
        .await
        .map(drop),
    }
}
