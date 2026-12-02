//! Compatibility open-by-directory. Project registration and session launch
//! remain distinct because a caller needs the durable workspace identity.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use chrono::Utc;
use vessel_proto::WorkspaceId;
use vessel_proto::registry::{
    WorkspaceBacking, WorkspaceDescriptor, WorkspaceLifecycle, WorkspaceVisibility,
};
use vessel_proto::workspace::{ProjectInfo, ProjectName, ProjectState};
use vessel_store::{Placement, StoreError};

use super::projects::{adding::existing_folder, expand_home};
use super::{WorkspaceError, Workspaces, policy};

/// The directory already opened, or a retained checkout needing exact restore admission.
#[derive(Debug)]
pub(crate) enum DirectoryOpen {
    /// The canonical active workspace is ready.
    Active(WorkspaceDescriptor),
    /// The retained backing requires the lifecycle service before it can be opened.
    Retained(WorkspaceDescriptor),
}

struct OpenDirectory {
    root: PathBuf,
    alias: Option<PathBuf>,
}

impl Workspaces {
    /// Open one exact foreground workspace without creating a session or checkout.
    pub(crate) async fn open_project_workspace(
        self: &Arc<Self>,
        path: PathBuf,
    ) -> Result<DirectoryOpen, WorkspaceError> {
        let directory = self.verified_open_directory(path).await?;
        if let Some(found) = self.existing_directory_workspace(&directory).await? {
            return Ok(found);
        }

        let project = self.insert_open_directory(directory, None).await?;
        // This admission prevents legacy project removal while the workspace
        // writer selects or creates the record.
        let admission = self.admit_project(project.id).await?;
        let placement = Placement {
            project: project.id,
            path: project.root,
        };
        let workspace = self
            .store
            .register_explicit_workspace(placement, WorkspaceId::random(), Utc::now())
            .await?
            .ok_or(WorkspaceError::UnknownProject(project.id))?;
        let opened = self
            .store
            .registry_workspace(workspace)
            .await?
            .ok_or(StoreError::RegistryMissing(workspace))?;
        drop(admission);
        match opened.descriptor.lifecycle {
            WorkspaceLifecycle::Active => Ok(DirectoryOpen::Active(opened.descriptor)),
            WorkspaceLifecycle::Archived { .. } => Ok(DirectoryOpen::Retained(opened.descriptor)),
            WorkspaceLifecycle::Archiving { .. } | WorkspaceLifecycle::Restoring { .. } => Err(
                WorkspaceError::Conflict("workspace placement changed; retry open".to_owned()),
            ),
        }
    }

    /// Register an existing directory without provisioning a workspace.
    pub(crate) async fn register_open_directory(
        self: &Arc<Self>,
        path: PathBuf,
        name: Option<ProjectName>,
    ) -> Result<ProjectInfo, WorkspaceError> {
        let directory = self.verified_open_directory(path).await?;
        self.insert_open_directory(directory, name).await
    }

    async fn verified_open_directory(
        &self,
        path: PathBuf,
    ) -> Result<OpenDirectory, WorkspaceError> {
        let requested = expand_home(&self.places.home, path);
        if !requested.is_absolute() {
            return Err(WorkspaceError::Invalid(
                "the directory must be an absolute path on the selected node".to_owned(),
            ));
        }
        let lexical = normalize_directory(&requested);
        let physical = existing_folder(lexical.clone()).await.map_err(|error| {
            if matches!(error, WorkspaceError::Invalid(_)) {
                WorkspaceError::ProjectDirectoryMissing {
                    path: requested.clone(),
                }
            } else {
                error
            }
        })?;
        // Keep a recorded alias even if the new spelling would otherwise
        // look canonical. Its previous execution authority cannot change.
        let state = self.state();
        let known = state.projects.values().find(|project| {
            project.info.directory_identity.as_deref().map_or_else(
                || same_spelling(&lexical, &project.info.root),
                |alias| same_spelling(&lexical, alias),
            )
        });
        if known.is_some_and(|project| project.info.root != physical) {
            return Err(WorkspaceError::Conflict(
                "the directory spelling has changed its execution root".to_owned(),
            ));
        }
        let alias = known
            .and_then(|project| project.info.directory_identity.clone())
            .or_else(|| (!same_spelling(&lexical, &physical)).then_some(lexical));
        Ok(OpenDirectory {
            root: physical,
            alias,
        })
    }

    async fn insert_open_directory(
        self: &Arc<Self>,
        directory: OpenDirectory,
        name: Option<ProjectName>,
    ) -> Result<ProjectInfo, WorkspaceError> {
        let OpenDirectory {
            root: physical,
            alias,
        } = directory;
        // The compatibility flow must re-use a project that was added normally
        // at this exact root. It cannot widen the selected subtree to its Git root.
        policy::check_root(&self.places, &physical)?;
        self.refuse_git_dir(&physical).await?;
        let git = match &self.git {
            Some(git) => match git.toplevel(&physical).await? {
                Some(root) => {
                    let top = existing_folder(root).await?;
                    // Git acts on the owning repository even when a project
                    // starts inside it. Apply the same refused-root policy
                    // before exposing Git on this narrower project.
                    policy::check_root(&self.places, &top)?;
                    true
                }
                None => false,
            },
            None => false,
        };
        self.insert_bound_project(physical, alias, git, name, ProjectState::Ready)
            .await
    }

    async fn existing_directory_workspace(
        self: &Arc<Self>,
        directory: &OpenDirectory,
    ) -> Result<Option<DirectoryOpen>, WorkspaceError> {
        let path = directory.root.as_path();
        let snapshot = self.store.workspace_registry().await?;
        let mut matching = {
            let state = self.state();
            snapshot
                .workspaces
                .into_iter()
                .filter(|row| {
                    row.path == path
                        && row.visibility == WorkspaceVisibility::Foreground
                        && match row.backing {
                            WorkspaceBacking::Managed { .. } => directory.alias.is_none(),
                            WorkspaceBacking::Local => {
                                state.projects.get(&row.project).is_some_and(|project| {
                                    project.info.directory_identity.as_ref()
                                        == directory.alias.as_ref()
                                })
                            }
                        }
                })
                .collect::<Vec<_>>()
        };
        matching.sort_by_key(|row| (row.created_at, row.id));
        if let Some(active) = matching
            .iter()
            .find(|row| row.lifecycle == WorkspaceLifecycle::Active)
        {
            let _admission = self.admit_project(active.project).await?;
            let checkout = self.resolve(active.root()).await?;
            if checkout.project != active.project || checkout.root.path() != path {
                return Err(WorkspaceError::Conflict(
                    "workspace placement changed; retry open".to_owned(),
                ));
            }
            let exact = self
                .store
                .registry_workspace(active.id)
                .await?
                .map(|record| record.descriptor)
                .filter(|current| {
                    current.project == active.project
                        && current.path == active.path
                        && current.backing == active.backing
                        && current.visibility == WorkspaceVisibility::Foreground
                        && current.lifecycle == WorkspaceLifecycle::Active
                })
                .ok_or_else(|| {
                    WorkspaceError::Conflict("workspace placement changed; retry open".to_owned())
                })?;
            return Ok(Some(DirectoryOpen::Active(exact)));
        }
        // Opening cannot silently create a twin of an archived or unsettled
        // workspace whose project still owns this path.
        let state = self.state();
        if let Some(row) = matching
            .iter()
            .find(|row| state.projects.contains_key(&row.project))
        {
            if matches!(row.lifecycle, WorkspaceLifecycle::Archived { .. }) {
                return Ok(Some(DirectoryOpen::Retained(row.clone())));
            }
            return Err(WorkspaceError::Conflict(
                "a workspace already owns this directory; inspect its lifecycle before opening"
                    .to_owned(),
            ));
        }
        Ok(None)
    }
}

fn normalize_directory(requested: &Path) -> PathBuf {
    let mut lexical = PathBuf::new();
    for part in requested.components() {
        if part == std::path::Component::ParentDir {
            let _parent = lexical.pop();
        } else {
            lexical.push(part.as_os_str());
        }
    }
    lexical
}

#[cfg(not(windows))]
pub(super) fn same_spelling(lexical: &Path, physical: &Path) -> bool {
    lexical == physical
}

#[cfg(windows)]
pub(super) fn same_spelling(lexical: &Path, physical: &Path) -> bool {
    let lexical = windows_spelling(lexical);
    let physical = windows_spelling(physical);
    match (lexical.to_str(), physical.to_str()) {
        (Some(left), Some(right)) => left.to_lowercase() == right.to_lowercase(),
        _ => lexical == physical,
    }
}

#[cfg(windows)]
fn windows_spelling(path: &Path) -> PathBuf {
    use std::path::{Component, Prefix};
    let mut parts = path.components();
    match parts.next() {
        Some(Component::Prefix(prefix)) => match prefix.kind() {
            Prefix::VerbatimDisk(drive) => {
                PathBuf::from(format!("{drive}:\\", drive = char::from(drive)))
                    .join(parts.as_path())
            }
            Prefix::VerbatimUNC(server, share) => PathBuf::from(r"\\")
                .join(server)
                .join(share)
                .join(parts.as_path()),
            _ => path.to_path_buf(),
        },
        _ => path.to_path_buf(),
    }
}

#[cfg(all(test, windows))]
mod windows_tests {
    use super::*;

    #[test]
    fn lexical_windows_paths_fold_case_and_ignore_the_namespace_prefix() {
        assert!(same_spelling(
            Path::new(r"C:\dev\work"),
            Path::new(r"\\?\c:\DEV\work")
        ));
        assert!(same_spelling(
            Path::new(r"\\host\share\work"),
            Path::new(r"\\?\UNC\HOST\SHARE\work")
        ));
        assert!(!same_spelling(
            Path::new(r"C:\dev\work"),
            Path::new(r"C:\dev\other")
        ));
    }
}
