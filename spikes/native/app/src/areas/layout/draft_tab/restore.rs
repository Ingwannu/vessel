//! A remembered draft can be mounted when the reopened session's registry arrives.
use super::{
    AgentEntry, ConnectionContext, LayoutKey, Offer, Shell, TabId, Target, WorkspaceDraftRef,
};
use super::{Context, Window, bound_connection};

#[cfg(test)]
mod tests;

/// One selected cold tab, bound to the reopening session's original admission.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::areas::layout) struct RememberedDraft {
    host: LayoutKey,
    tab: TabId,
    reference: WorkspaceDraftRef,
    connection: ConnectionContext,
}

impl RememberedDraft {
    fn capture(shell: &Shell, window: &Window) -> Option<Self> {
        let host = super::super::key(shell).ok()?;
        let (tab, Target::WorkspaceDraft(reference)) = shell.layout_selected_tab(&host, window)?
        else {
            return None;
        };
        if shell
            .workspace_draft_field(&reference.workspace_key(), reference.draft)
            .is_some()
        {
            return None;
        }
        let open = shell.areas.session.open.as_ref()?;
        // Original-only Link leases are opaque on this receiver. The sidebar's
        // address binding can be checked against the locally admitted epoch.
        if open.binding.as_ref()?.on_original_connection() {
            return None;
        }
        let connection = bound_connection(shell, open)?;
        (connection.node() == reference.node).then_some(Self {
            host,
            tab,
            reference,
            connection,
        })
    }

    fn ready(&self, shell: &Shell, window: &Window) -> Option<Offer> {
        if Self::capture(shell, window).as_ref() != Some(self) {
            return None;
        }
        let AgentEntry::Workspace(offer) = AgentEntry::capture(shell) else {
            return None;
        };
        (offer.connection == self.connection && offer.matches(self.reference)).then_some(offer)
    }
}

impl Shell {
    /// Session navigation owns the right to restore a cold selected editor.
    pub(crate) fn restore_reopened_workspace_input(
        &mut self,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        self.areas.layout.remembered_draft = RememberedDraft::capture(self, window);
        self.restore_workspace_input(window, cx);
    }

    /// Explicit tab selection or departure supersedes deferred focus.
    pub(crate) fn cancel_remembered_draft_restore(&mut self) {
        self.areas.layout.remembered_draft = None;
    }

    /// Settle a ready claim after the session frame has projected its selection.
    pub(in crate::areas::layout) fn restore_draft_when_admitted(
        &self,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let Some(claim) = self.areas.layout.remembered_draft.as_ref() else {
            return;
        };
        let Some(offer) = claim.ready(self, window) else {
            return;
        };
        let claim = claim.clone();
        // The existing registry follow requests a frame after it settles. Only
        // a ready claim requests a callback, keeping loading free of polling.
        cx.on_next_frame(window, move |shell, window, cx| {
            shell.finish_draft_restore(&claim, &offer, window, cx);
        });
    }

    fn finish_draft_restore(
        &mut self,
        claim: &RememberedDraft,
        offer: &Offer,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        if self.areas.layout.remembered_draft.as_ref() != Some(claim) {
            return;
        }
        self.cancel_remembered_draft_restore();
        if claim.ready(self, window).as_ref() != Some(offer) {
            return;
        }
        if let Err(problem) = self.mount_workspace_draft(claim.reference, offer, window, cx) {
            self.layout_result(Err(problem), cx);
        } else if window.focused(cx).is_none() {
            self.restore_workspace_input(window, cx);
        }
    }
}
