//! W12's tab host keeps its session layout. A draft carries its own W3 workspace key.
use crate::{routes::Route, shell::Shell};
use vessel_app_kit::ui::{Context, Window};
use vessel_app_view::composer::{context::ContextText, drafts::DraftKey};
use vessel_app_view::connection::ConnectionContext;
use vessel_app_view::creation::{DraftDestination, DraftSeed, Launch, SeedPlace};
use vessel_app_view::labels::ActiveWorkspace;
use vessel_app_view::layout::{
    AgentRole, DraftId, Layout, LayoutError, LayoutKey, OpenIntent, PaneId, Placement, TabId,
    Target, WorkspaceDraftRef,
};
use vessel_app_view::machine_book::Name;
use vessel_proto::{SessionId, WorkspaceId, workspace_labels::WORKSPACE_LABELS};

mod restore;
pub(super) use restore::RememberedDraft;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Offer {
    connection: ConnectionContext,
    session: SessionId,
    workspace: WorkspaceId,
    placement: ActiveWorkspace,
}

/// The header captures this when its menu opens, before a later click can race a rebind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum AgentEntry {
    Legacy,
    Workspace(Offer),
    Unavailable,
}

impl AgentEntry {
    pub(super) fn capture(shell: &Shell) -> Self {
        let Some(open) = shell.areas.session.open.as_ref() else {
            return Self::Unavailable;
        };
        let Some(binding) = open.binding.as_ref() else {
            return Self::Legacy;
        };
        let Some(connection) = bound_connection(shell, open) else {
            return Self::Unavailable;
        };
        let Some(protocol) = shell.fleet.protocol_of(binding.host.as_str()) else {
            return Self::Unavailable;
        };
        if WORKSPACE_LABELS.is_none_or(|floor| protocol < floor) {
            return Self::Legacy;
        }
        let Some(registry) = shell.areas.labels.current_registry(&connection) else {
            return Self::Unavailable;
        };
        let Some(workspace) = registry.workspace(open.session, None) else {
            return Self::Legacy;
        };
        let Some(placement) = registry.active_workspace(workspace) else {
            return Self::Unavailable;
        };
        Self::Workspace(Offer {
            connection,
            session: open.session,
            workspace,
            placement,
        })
    }

    pub(super) fn open(
        &self,
        shell: &mut Shell,
        host: &LayoutKey,
        pane: PaneId,
        window: &mut Window,
        cx: &mut Context<'_, Shell>,
    ) {
        if *self != Self::capture(shell) {
            shell.layout_result(Err(LayoutError::InvalidState), cx);
            return;
        }
        let result = match self {
            Self::Legacy => {
                shell.go(Route::Draft, window, cx);
                return;
            }
            Self::Unavailable => Err(LayoutError::InvalidState),
            Self::Workspace(offer) => shell.open_workspace_draft(host, pane, offer, window, cx),
        };
        if let Err(problem) = result {
            shell.layout_result(Err(problem), cx);
        }
    }
}

fn bound_connection(
    shell: &Shell,
    open: &crate::areas::session::Open,
) -> Option<ConnectionContext> {
    let binding = open.binding.as_ref()?;
    let connection = shell.attachment_context(&binding.host)?;
    (binding.address.node == connection.node()
        && binding.address.session == open.session
        && binding.host.as_str() == open.machine)
        .then_some(connection)
}

impl Offer {
    fn matches(&self, reference: WorkspaceDraftRef) -> bool {
        self.connection.node() == reference.node && self.workspace == reference.workspace
    }
}

impl Shell {
    fn open_workspace_draft(
        &mut self,
        host: &LayoutKey,
        pane: PaneId,
        offer: &Offer,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) -> Result<(), LayoutError> {
        let reference = WorkspaceDraftRef {
            node: offer.connection.node(),
            workspace: offer.workspace,
            draft: DraftId::random(),
        };
        let before = super::read_layout(self, host, Clone::clone);
        let mut next = before.clone();
        // Validate the pane and the existing file-retention guard before
        // allocation. The draft owner must accept the seed before publication.
        let _tab = next.open(
            Target::WorkspaceDraft(reference),
            OpenIntent::New,
            Placement::Pane(pane),
            AgentRole::Unknown,
            super::mode(window),
        )?;
        super::file_guard::preserve(&before, &next)?;
        self.mount_workspace_draft(reference, offer, window, cx)?;
        self.update_layout(
            host,
            |layout| {
                *layout = next;
                Ok(())
            },
            cx,
        )?;
        self.restore_workspace_input(window, cx);
        Ok(())
    }

    /// Rendering and composer routing address the same admitted draft owner.
    pub(crate) fn admitted_draft_panel(
        &self,
        host: &LayoutKey,
        target: &Target,
    ) -> Option<WorkspaceDraftRef> {
        let reference = self.draft_tab_reference(host, target)?;
        self.workspace_draft_placement_current(reference)
            .then_some(reference)
    }

    fn draft_tab_reference(&self, host: &LayoutKey, target: &Target) -> Option<WorkspaceDraftRef> {
        let reference = target.workspace_draft(host)?;
        match host {
            LayoutKey::Workspace { .. } => {
                (*host == reference.workspace_key()).then_some(reference)
            }
            LayoutKey::Session { session, .. } => {
                let AgentEntry::Workspace(offer) = AgentEntry::capture(self) else {
                    return None;
                };
                (offer.session == *session && offer.matches(reference)).then_some(reference)
            }
        }
    }

    /// A remembered tab can rehydrate text only after explicit selection and exact placement.
    fn prepare_draft_tab(
        &mut self,
        host: &LayoutKey,
        target: &Target,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) -> Result<(), LayoutError> {
        if target.workspace_draft(host).is_none() {
            return Ok(());
        }
        let reference = self
            .draft_tab_reference(host, target)
            .ok_or(LayoutError::InvalidState)?;
        if self.workspace_draft_placement_current(reference) {
            return Ok(());
        }
        // A live editor from a retired epoch stays retained and cannot be
        // silently re-admitted. Reload has no live editor to replace.
        if self
            .workspace_draft_field(&reference.workspace_key(), reference.draft)
            .is_some()
        {
            return Err(LayoutError::InvalidState);
        }
        let AgentEntry::Workspace(offer) = AgentEntry::capture(self) else {
            return Err(LayoutError::InvalidState);
        };
        self.mount_workspace_draft(reference, &offer, window, cx)
    }

    pub(super) fn select_in_layout(
        &mut self,
        select: impl FnOnce(&mut Layout) -> Result<Option<TabId>, LayoutError>,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) -> Result<(), LayoutError> {
        let host = super::key(self)?;
        let before = super::read_layout(self, &host, Clone::clone);
        let mut next = before.clone();
        let tab = select(&mut next)?;
        let target = tab.and_then(|tab| next.tab(tab).map(vessel_app_view::layout::Tab::target));
        super::file_guard::preserve(&before, &next)?;
        let focus = target.is_some_and(|target| {
            target.workspace_draft(&host).is_some()
                || before
                    .action_context(&host)
                    .target()
                    .is_some_and(|previous| previous.workspace_draft(&host).is_some())
        });
        if let Some(target) = target {
            self.prepare_draft_tab(&host, target, window, cx)?;
        }
        super::with_layout_at(self, &host, |layout| {
            *layout = next;
            Ok(())
        })?;
        if tab.is_some() {
            self.cancel_remembered_draft_restore();
        }
        if focus {
            self.restore_workspace_input(window, cx);
        }
        Ok(())
    }

    fn mount_workspace_draft(
        &mut self,
        reference: WorkspaceDraftRef,
        offer: &Offer,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) -> Result<(), LayoutError> {
        if !offer.matches(reference)
            || self
                .areas
                .composer
                .drafts
                .is_abandoned(DraftKey::from(reference))
            || self
                .areas
                .labels
                .active_workspace(&offer.connection, offer.workspace)
                != Some(offer.placement)
        {
            return Err(LayoutError::InvalidState);
        }
        let machine = Name::parse(offer.connection.machine().as_str()).map_err(|problem| {
            tracing::debug!(?problem, "workspace draft machine name refused");
            LayoutError::InvalidIdentity
        })?;
        let text = ContextText::parse(self.areas.composer.drafts.text(DraftKey::from(reference)))
            .map_err(|problem| {
            tracing::debug!(%problem, "kept workspace draft text refused");
            LayoutError::InvalidState
        })?;
        self.seed_draft(
            reference.draft,
            DraftSeed {
                destination: DraftDestination {
                    machine,
                    node: reference.node,
                },
                place: SeedPlace::ExistingWorkspace(reference.workspace),
                launch: Launch::Chat,
                text,
                history: None,
            },
            &offer.connection,
            window,
            cx,
        )
        .map_err(|problem| {
            tracing::debug!(%problem, "workspace draft seed refused");
            LayoutError::InvalidState
        })
    }
}
