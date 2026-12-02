//! Stable result identities for the Command Center's workspace action list.

use crate::{connection::ConnectionContext, localization::Translator};
use vessel_proto::SessionId;

use super::{PaletteEntry, PaletteGroup, PaletteTarget};

/// The original admission of the displayed workspace's session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceSelection {
    /// Reachable only through this node and connection generation.
    pub connection: ConnectionContext,
    /// The surface that already supplies the workspace actions.
    pub session: SessionId,
}

/// Existing workspace controls available from the nested list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkspaceAction {
    /// Copy the workspace path already described by this session.
    CopyPath,
    /// Open or reveal its Scripts panel.
    Scripts,
}

impl<S, T> PaletteEntry<S, T> {
    /// A root result opening the selected workspace's actions.
    #[must_use]
    pub fn workspace_actions(selection: WorkspaceSelection, words: &Translator) -> Self {
        Self::new(
            format!(
                "workspace-actions:{}:{}:{}",
                selection.connection.node(),
                selection.connection.epoch(),
                selection.session
            ),
            words.layout().workspace_actions().to_owned(),
            PaletteGroup::Actions,
            PaletteTarget::WorkspaceActions(selection),
        )
    }

    /// A leaf with the same localized label as its workspace control.
    #[must_use]
    pub fn workspace_action(
        selection: WorkspaceSelection,
        action: WorkspaceAction,
        label: &str,
    ) -> Self {
        let id = match action {
            WorkspaceAction::CopyPath => "copy-workspace-path",
            WorkspaceAction::Scripts => "workspace-scripts",
        };
        Self::new(
            id.to_owned(),
            label.to_owned(),
            PaletteGroup::Actions,
            PaletteTarget::WorkspaceAction(selection, action),
        )
    }
}
