//! The project and workspace subset of the Vessel 1.0 Paseo session schema.
//! Transport inserts the request ID and checks response kind and correlation.

use serde::Deserialize;
use serde_json::{Value, json};

use super::{
    DirectoryPath, HostDirectory, Project, ProjectId, Workspace, WorkspaceCursor, WorkspaceId,
};

const WORKSPACE_PAGE_SIZE: u16 = 50;
const FOLDER_LIMIT: u16 = 30;

pub(super) enum Request<'a> {
    Hosts,
    Projects,
    Workspaces {
        project: &'a ProjectId,
        cursor: Option<&'a WorkspaceCursor>,
    },
    Folders {
        query: &'a str,
    },
    AddProject {
        cwd: &'a DirectoryPath,
    },
    OpenDirectory {
        cwd: &'a DirectoryPath,
    },
}

impl Request<'_> {
    pub(super) fn encode(self) -> (Value, &'static str) {
        match self {
            Self::Hosts => (json!({"type": "hosts.list.request"}), "hosts.list.response"),
            Self::Projects => (
                json!({"type": "project.list.request"}),
                "project.list.response",
            ),
            Self::Workspaces { project, cursor } => {
                let page = cursor.map_or_else(
                    || json!({"limit": WORKSPACE_PAGE_SIZE}),
                    |cursor| json!({"limit": WORKSPACE_PAGE_SIZE, "cursor": cursor}),
                );
                (
                    json!({
                        "type": "fetch_workspaces_request",
                        "filter": {"projectId": project.as_str()},
                        // A changing agent status or activity timestamp should not move a
                        // workspace across the current page boundary.
                        "sort": [{"key": "name", "direction": "asc"}],
                        "page": page,
                    }),
                    "fetch_workspaces_response",
                )
            }
            Self::Folders { query } => (
                json!({
                    "type": "directory_suggestions_request",
                    "query": query,
                    "includeDirectories": true,
                    "includeFiles": false,
                    "limit": FOLDER_LIMIT,
                }),
                "directory_suggestions_response",
            ),
            Self::AddProject { cwd } => (
                json!({"type": "project.add.request", "cwd": cwd.as_str()}),
                "project.add.response",
            ),
            Self::OpenDirectory { cwd } => (
                json!({"type": "open_project_request", "cwd": cwd.as_str()}),
                "open_project_response",
            ),
        }
    }
}

#[derive(Deserialize)]
pub(super) struct Response<T> {
    pub(super) payload: T,
}

#[derive(Deserialize)]
pub(super) struct Hosts {
    pub(super) directory: HostDirectory,
}

#[derive(Deserialize)]
pub(super) struct Projects {
    pub(super) projects: Vec<Project>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Workspaces {
    pub(super) entries: Vec<WireWorkspace>,
    pub(super) page_info: Page,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Page {
    pub(super) next_cursor: Option<WorkspaceCursor>,
    pub(super) has_more: bool,
}

#[derive(Deserialize)]
pub(super) struct ProjectAdded {
    pub(super) project: Option<Project>,
    pub(super) error: Option<String>,
}

#[derive(Deserialize)]
pub(super) struct OpenProject {
    pub(super) workspace: Option<WireWorkspace>,
    pub(super) error: Option<String>,
}

#[derive(Deserialize)]
pub(super) struct DirectorySuggestions {
    // The daemon returns this dedicated directory array alongside mixed entries.
    pub(super) directories: Vec<DirectoryPath>,
    pub(super) error: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct WireWorkspace {
    id: WorkspaceId,
    #[serde(flatten)]
    project: Project,
    name: String,
    workspace_directory: Option<DirectoryPath>,
}

impl WireWorkspace {
    pub(super) fn resolve(self) -> Workspace {
        // Older directory descriptors omit the checkout field. Match the TS
        // schema's fallback while retaining an explicitly supplied worktree.
        let directory = self
            .workspace_directory
            .unwrap_or_else(|| self.project.root.clone());
        Workspace {
            id: self.id,
            project: self.project,
            name: self.name,
            directory,
        }
    }
}
