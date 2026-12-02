//! Resolve scoped plugin buttons from the current catalog. A capture binds to
//! an exact node and helper generation so a reconnect cannot redirect a click.

use vessel_proto::plugins::{
    Action, Availability, Button, ButtonBehavior, ClientInstallation, ContributionAddress,
    ContributionContent, InvokeContext, PluginCatalog,
};
use vessel_proto::{NodeId, ProjectId, SessionId, WorkspaceId, WorktreeId};

use crate::devices::MachineKey;

use super::{Catalogs, PluginRun, ScreenAddress, call_of};

/// The registry-backed workspace that contains the header or composer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ButtonScope {
    /// The current connection's machine alias.
    pub machine: MachineKey,
    /// The node identity, independent of the alias.
    pub node: NodeId,
    /// Logical workspace from the membership registry.
    pub workspace: WorkspaceId,
    /// Project used by the plugin's invoke context.
    pub project: ProjectId,
    /// Worktree, when the workspace is running in one.
    pub worktree: Option<WorktreeId>,
}

/// Which owner may display a registered button, with the composer’s agent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonSlot {
    /// The workspace header.
    Header,
    /// The existing session composer.
    Composer(SessionId),
}

impl ButtonSlot {
    fn declared_button(
        self,
        content: &ContributionContent,
        target: WorkspaceId,
    ) -> Option<&Button> {
        match content {
            ContributionContent::HeaderButton { workspace, button } => {
                (self == Self::Header && *workspace == target).then_some(button)
            }
            ContributionContent::ComposerPill {
                workspace,
                agent,
                button,
            } => (self == Self::Composer(*agent) && *workspace == target).then_some(button),
            ContributionContent::Screen { .. }
            | ContributionContent::SettingsScreen { .. }
            | ContributionContent::Panel { .. }
            | ContributionContent::FilePanel { .. }
            | ContributionContent::Sidebar { .. }
            | ContributionContent::Command { .. }
            | ContributionContent::SlashCommand { .. }
            | ContributionContent::AttachmentSource { .. }
            | ContributionContent::TimelineRenderer { .. } => None,
        }
    }

    const fn context(self, scope: &ButtonScope) -> InvokeContext {
        let ButtonScope {
            project, worktree, ..
        } = scope;
        match self {
            Self::Header => InvokeContext::Workspace {
                project: *project,
                worktree: *worktree,
            },
            Self::Composer(agent) => InvokeContext::Agent {
                project: *project,
                worktree: *worktree,
                agent,
            },
        }
    }
}

/// A visible direct-action button. Read-only callers can still see disabled
/// controls and use buttons that open a declared screen.
#[derive(Debug)]
pub struct ScopedButton<'a> {
    /// Identity to retain and resolve again when selected.
    pub address: ContributionAddress,
    /// The plugin's display label.
    pub title: &'a str,
    /// What an enabled button does now.
    pub run: Option<PluginRun>,
}

impl Catalogs {
    /// Direct actions from the current catalog for this host, workspace and slot.
    #[must_use]
    pub fn scoped_buttons(&self, scope: &ButtonScope, slot: ButtonSlot) -> Vec<ScopedButton<'_>> {
        let Some(catalog) = self.current(&scope.machine) else {
            return Vec::new();
        };
        if catalog.catalog.node() != scope.node {
            return Vec::new();
        }
        let mut buttons = Vec::new();
        for installation in catalog.catalog.installations() {
            for item in installation.document().contributions() {
                let Some(button) = slot.declared_button(&item.content, scope.workspace) else {
                    continue;
                };
                let ButtonBehavior::Action { action } = &button.behavior else {
                    continue;
                };
                if button.availability == Availability::Hidden
                    || matches!(action, Action::OpenSettings { .. })
                {
                    continue;
                }
                let run = if button.availability == Availability::Enabled {
                    button_action(action, scope, slot, installation, catalog)
                } else {
                    None
                };
                buttons.push(ScopedButton {
                    address: ContributionAddress {
                        installation: installation.address().clone(),
                        kind: item.content.kind(),
                        contribution: item.id.clone(),
                    },
                    title: button.title.as_str(),
                    run,
                });
            }
        }
        buttons
    }
}

fn button_action(
    action: &Action,
    scope: &ButtonScope,
    slot: ButtonSlot,
    installation: &ClientInstallation,
    catalog: &PluginCatalog,
) -> Option<PluginRun> {
    match action {
        Action::Invoke { method, input } if catalog.may_invoke => Some(PluginRun::Invoke(call_of(
            &scope.machine,
            installation,
            method,
            input.clone(),
            slot.context(scope),
        ))),
        Action::OpenScreen { screen } => Some(PluginRun::Open(ScreenAddress {
            machine: scope.machine.clone(),
            plugin: installation.address().plugin.clone(),
            screen: screen.clone(),
        })),
        Action::Invoke { .. } | Action::OpenSettings { .. } => None,
    }
}
