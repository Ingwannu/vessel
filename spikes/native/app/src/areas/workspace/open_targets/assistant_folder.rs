//! Local authority for one directory handoff. The workspace read API never
//! sees this path. Conversation owns the user's press and its lifetime.

use std::io;
use std::path::{Component, Path, PathBuf, Prefix};
use std::sync::Arc;

use gpui::GraphicalEnvironment;
use vessel_app_view::connection::ConnectionContext;
use vessel_app_view::open_targets::guard::desktop_path;
use vessel_app_view::workspace::markdown_paths::AssistantFolder;

use super::{Launcher, SharedProbe};
use crate::shell::Shell;

/// The directory opener available for this computer. It cannot start editors.
pub(crate) struct LocalDirectoryLauncher {
    probe: SharedProbe,
    launcher: Arc<dyn Launcher>,
}

/// A verified existing directory outside the original checkout.
pub(crate) struct OutsideDirectory(PathBuf);

/// What local metadata says about the selected directory.
pub(crate) enum FolderResolution {
    /// The user may hand this directory to the local file manager.
    Outside(OutsideDirectory),
    /// Keep this directory under the ordinary workspace route.
    Inside,
    /// No verified directory was available.
    Unavailable,
}

impl Shell {
    /// Issue the native directory authority only to the current admitted local node.
    pub(crate) fn local_directory_launcher(
        &self,
        connection: &ConnectionContext,
    ) -> Option<LocalDirectoryLauncher> {
        if !self.on_this_computer(Some(connection.node()))
            || !self.fleet.machines.iter().any(|machine| {
                machine.name == connection.machine().as_str()
                    && machine.connection_context().as_ref() == Some(connection)
            })
        {
            return None;
        }
        let open = &self.areas.workspace.open;
        Some(LocalDirectoryLauncher {
            probe: open.probe.clone()?,
            launcher: Arc::clone(&open.launcher),
        })
    }
}

impl LocalDirectoryLauncher {
    /// Resolve off the UI thread. A path spelled inside the checkout cannot
    /// use this route even if a symlink would take it outside.
    pub(crate) fn resolve(&self, link: &AssistantFolder, root: &Path) -> FolderResolution {
        let home = self.probe.env().home.as_deref().map(Path::new);
        let Some(path) = link.on_computer(home).map(desktop_path) else {
            return FolderResolution::Unavailable;
        };
        if under(&path, &desktop_path(root.to_path_buf())) {
            return FolderResolution::Inside;
        }
        let Ok(root) = self.probe.canonical(root).map(desktop_path) else {
            return FolderResolution::Unavailable;
        };
        if under(&path, &root) {
            return FolderResolution::Inside;
        }
        let Ok(path) = self.probe.canonical(&path) else {
            return FolderResolution::Unavailable;
        };
        if !path.is_dir() {
            return FolderResolution::Unavailable;
        }
        let path = desktop_path(path);
        if under(&path, &root) {
            return FolderResolution::Inside;
        }
        if cfg!(windows)
            && !matches!(path.components().next(), Some(Component::Prefix(prefix))
                if matches!(prefix.kind(), Prefix::Disk(_)))
        {
            return FolderResolution::Unavailable;
        }
        FolderResolution::Outside(OutsideDirectory(path))
    }

    /// Hand the verified directory to the same platform launcher as Open folder.
    ///
    /// # Errors
    ///
    /// The desktop rejected the handoff or the directory stopped being available.
    pub(crate) fn open(
        &self,
        directory: &OutsideDirectory,
        environment: Option<GraphicalEnvironment>,
    ) -> io::Result<()> {
        self.launcher.open_folder(&directory.0, environment)
    }
}

fn under(path: &Path, root: &Path) -> bool {
    if cfg!(windows) {
        let mut parts = path.components();
        return root.components().all(|root_part| {
            parts.next().is_some_and(|path_part| {
                path_part.as_os_str().to_string_lossy().to_lowercase()
                    == root_part.as_os_str().to_string_lossy().to_lowercase()
            })
        });
    }
    path.starts_with(root)
}
