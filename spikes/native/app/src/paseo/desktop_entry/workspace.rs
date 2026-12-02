//! Authorize user-initiated native file actions on the configured local manager.

use std::{
    collections::HashSet,
    fs, io,
    path::{Component, Path, PathBuf},
};

use gpui::GraphicalEnvironment;
use thiserror::Error;
use tokio::{sync::watch, task::JoinError};
use vessel_app_link::paseo::{
    projects::{DirectoryError, DirectoryPath, HostId, ProjectDirectory, ProjectId, WorkspaceId},
    transport::{PaseoClient, PaseoConnection, PaseoGeneration},
};
use vessel_app_view::open_targets::{
    Checked, Kind, Plan, TargetId, Unavailable, guard::desktop_path, list, plan,
};
use vessel_proto::workspace::{InvalidRelPath, RelPath};

use crate::areas::workspace::desktop_open_targets;

/// Issued only by the configured local manager mount.
#[derive(Clone)]
pub(in crate::paseo) struct LocalDesktop {
    origin: watch::Receiver<PaseoConnection>,
    navigation: watch::Receiver<()>,
}

impl LocalDesktop {
    /// Bind actions to the window's navigation signal.
    pub(in crate::paseo) fn new(client: &PaseoClient, navigation: watch::Receiver<()>) -> Self {
        Self {
            origin: client.connection(),
            navigation,
        }
    }

    /// The connection object carries local authority even when a routed or
    /// direct endpoint reports the same identity.
    pub(in crate::paseo) fn for_client(&self, client: &PaseoClient) -> Option<&Self> {
        self.origin
            .same_channel(&client.connection())
            .then_some(self)
    }

    /// Capture the selected workspace within the current authenticated generation.
    pub(in crate::paseo) fn capture(
        &self,
        client: &PaseoClient,
        generation: PaseoGeneration,
        project: &str,
        workspace: &str,
        directory: &str,
    ) -> Option<WorkspaceAction> {
        let _manager = self.for_client(client)?;
        let mut navigation = self.navigation.clone();
        drop(navigation.borrow_and_update());
        let connection = client.connection();
        let server = {
            let state = connection.borrow();
            let PaseoConnection::Connected {
                generation: now,
                server,
            } = &*state
            else {
                return None;
            };
            if *now != generation {
                return None;
            }
            server.server_id.clone()
        };
        Some(WorkspaceAction {
            client: client.clone(),
            generation,
            navigation,
            project: ProjectId::try_from(project.to_owned()).ok()?,
            server: HostId::try_from(server).ok()?,
            workspace: WorkspaceId::try_from(workspace.to_owned()).ok()?,
            directory: DirectoryPath::try_from(directory.to_owned()).ok()?,
        })
    }
}

/// An intent that expires when navigation or the authenticated session changes.
#[derive(Clone)]
pub(in crate::paseo) struct WorkspaceAction {
    client: PaseoClient,
    generation: PaseoGeneration,
    navigation: watch::Receiver<()>,
    project: ProjectId,
    server: HostId,
    workspace: WorkspaceId,
    directory: DirectoryPath,
}

/// Refusal or native handoff failure shown in the originating Files page.
/// Display omits the source because the OS or daemon may include local details.
#[derive(Debug, Error)]
pub(in crate::paseo) enum Problem {
    #[error("The workspace selection changed.")]
    Stale,
    #[error("The local daemon could not verify this registered workspace.")]
    Unregistered,
    #[error("The local daemon could not verify this registered workspace.")]
    RegistryRead(#[source] DirectoryError),
    #[error("The local daemon could not verify this registered workspace.")]
    RegistryTask(#[source] JoinError),
    #[error("Choose an accessible local file or folder inside this workspace.")]
    Refused,
    #[error("Choose an accessible local file or folder inside this workspace.")]
    PathAccess(#[source] io::Error),
    #[error("Choose an accessible local file or folder inside this workspace.")]
    RelativePath(#[source] InvalidRelPath),
    #[error("The chosen editor is unavailable on this computer.")]
    EditorUnavailable,
    #[error("The chosen editor is unavailable on this computer.")]
    XcodeDocumentMissing,
    #[error("The desktop could not open this path.")]
    LaunchFailed(#[source] io::Error),
    #[error("The desktop could not open this path.")]
    LaunchTask(#[source] JoinError),
    #[error("The file picker could not open.")]
    PickerFailed,
    #[error("The file picker could not open.")]
    PickerClosed,
    #[error("The file picker could not open.")]
    PickerTask(#[source] JoinError),
}

impl WorkspaceAction {
    /// The authenticated pair that identifies this project's editor preference.
    pub(in crate::paseo) fn preference_key(&self) -> (&str, &str) {
        (self.server.as_str(), self.project.as_str())
    }

    /// Check the retained navigation intent and generation before using the OS.
    pub(in crate::paseo) fn current(&self) -> Result<(), Problem> {
        if !matches!(self.navigation.has_changed(), Ok(false))
            || !matches!(
                &*self.client.connection().borrow(),
                PaseoConnection::Connected { generation, .. } if *generation == self.generation
            )
        {
            return Err(Problem::Stale);
        }
        Ok(())
    }

    /// Look up the active workspace on the captured project's authenticated client.
    pub(in crate::paseo) async fn verify_registration(&self) -> Result<(), Problem> {
        let registry = ProjectDirectory::new(self.client.clone(), self.generation);
        let mut cursor = None;
        let mut seen = HashSet::new();
        loop {
            self.current()?;
            let page = registry
                .workspaces(&self.project, cursor.as_ref())
                .await
                .map_err(Problem::RegistryRead)?;
            if let Some(row) = page.entries.iter().find(|row| row.id == self.workspace) {
                if row.directory != self.directory {
                    return Err(Problem::Unregistered);
                }
                return self.current();
            }
            let next = page.next.ok_or(Problem::Unregistered)?;
            if !seen.insert(next.clone()) {
                return Err(Problem::Unregistered);
            }
            cursor = Some(next);
        }
    }

    /// Discover compatible installed editors for the exact workspace root.
    pub(in crate::paseo) fn editors(&self) -> Result<Vec<TargetId>, Problem> {
        self.current()?;
        let root = self.root()?;
        let (probe, _) = desktop_open_targets();
        let probe = probe.ok_or(Problem::EditorUnavailable)?;
        Ok(list(&*probe, Some(&root))
            .into_iter()
            .filter(|target| target.kind() == Kind::Editor)
            .collect())
    }

    /// Hand the workspace or file location to a known installed editor.
    pub(in crate::paseo) fn open_editor(
        &self,
        preferred: Option<TargetId>,
        file: Option<&RelPath>,
        line: Option<u32>,
        column: Option<u32>,
    ) -> Result<(), Problem> {
        self.current()?;
        let root = self.root()?;
        let file = file
            .map(|file| checked_file(&root, &file.under(&root)))
            .transpose()?;
        let request = Checked {
            folder: root.clone(),
            file,
            line,
            column,
        };
        let (probe, launcher) = desktop_open_targets();
        let probe = probe.ok_or(Problem::EditorUnavailable)?;
        let editor = preferred.or_else(|| {
            list(&*probe, Some(&root))
                .into_iter()
                .find(|target| target.kind() == Kind::Editor)
        });
        let editor = editor.ok_or(Problem::EditorUnavailable)?;
        let (program, args) = match plan(editor, &request, &*probe) {
            Ok(Plan::Start { program, args }) => (program, args),
            Ok(Plan::Reveal(_) | Plan::OpenFolder(_)) | Err(Unavailable::NotInstalled(_)) => {
                return Err(Problem::EditorUnavailable);
            }
            // The planner's Xcode error includes a path. Keep only its reason.
            Err(Unavailable::NoXcodeDocument(_)) => return Err(Problem::XcodeDocumentMissing),
        };
        // The registry can select a checkout, but can never select the
        // executable from that checkout, even through a PATH symlink.
        if local_path(&program)?.starts_with(&root) || program.starts_with(&root) {
            return Err(Problem::Refused);
        }
        if editor == TargetId::Xcode {
            let document = args.get(2).ok_or(Problem::Refused)?;
            let _workspace_document = relative(&root, &local_path(Path::new(document))?)?;
        }
        self.current()?;
        launcher
            .start(&program, &args)
            .map_err(Problem::LaunchFailed)
    }

    /// Hand the checked directory to the platform's file manager.
    pub(in crate::paseo) fn open_folder(
        &self,
        environment: Option<GraphicalEnvironment>,
    ) -> Result<(), Problem> {
        self.current()?;
        let root = self.root()?;
        self.current()?;
        desktop_open_targets()
            .1
            .open_folder(&root, environment)
            .map_err(Problem::LaunchFailed)
    }

    /// Convert one checked picker file into an authenticated Files read target.
    pub(in crate::paseo) fn chosen_file(
        &self,
        root: &Path,
        chosen: &Path,
    ) -> Result<RelPath, Problem> {
        self.current()?;
        if self.root()? != root {
            return Err(Problem::Refused);
        }
        let file = checked_file(root, chosen)?;
        relative(root, &file)
    }

    /// Validate native directory access before showing the platform picker.
    pub(in crate::paseo) fn root(&self) -> Result<PathBuf, Problem> {
        let root = local_path(Path::new(self.directory.as_str()))?;
        // Check actual access with the desktop user's permissions.
        let _readable = fs::read_dir(&root).map_err(Problem::PathAccess)?;
        Ok(root)
    }
}

fn local_path(path: &Path) -> Result<PathBuf, Problem> {
    if !local_absolute(path) {
        return Err(Problem::Refused);
    }
    let canonical = desktop_path(fs::canonicalize(path).map_err(Problem::PathAccess)?);
    if !local_absolute(&canonical) {
        return Err(Problem::Refused);
    }
    Ok(canonical)
}

fn local_absolute(path: &Path) -> bool {
    if !path.is_absolute() {
        return false;
    }
    #[cfg(windows)]
    {
        use std::path::Prefix;
        let mut parts = path.components();
        if !matches!(
            parts.next(),
            Some(Component::Prefix(prefix))
                if matches!(prefix.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_))
        ) {
            return false;
        }
        if parts.any(|part| part.as_os_str().as_encoded_bytes().contains(&b':')) {
            return false;
        }
    }
    true
}

fn checked_file(root: &Path, path: &Path) -> Result<PathBuf, Problem> {
    let file = local_path(path)?;
    let _workspace_file = relative(root, &file)?;
    if !file.is_file() {
        return Err(Problem::Refused);
    }
    let _readable = fs::File::open(&file).map_err(Problem::PathAccess)?;
    Ok(file)
}

fn relative(root: &Path, path: &Path) -> Result<RelPath, Problem> {
    let Ok(path) = path.strip_prefix(root) else {
        return Err(Problem::Refused);
    };
    let parts = path
        .components()
        .map(|part| match part {
            Component::Normal(name) => name.to_str().ok_or(Problem::Refused),
            Component::Prefix(_)
            | Component::RootDir
            | Component::CurDir
            | Component::ParentDir => Err(Problem::Refused),
        })
        .collect::<Result<Vec<_>, _>>()?;
    if parts.is_empty() {
        return Err(Problem::Refused);
    }
    parts.join("/").parse().map_err(Problem::RelativePath)
}
