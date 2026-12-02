//! Reopen observes a retained send, with no send/start authority. Each
//! observation belongs to the exact bound session and the selected epoch.

use crate::shell::Shell;
use vessel_app_kit::ui::Context;
use vessel_app_link::attachments::local::PendingPrompt;
use vessel_app_link::{
    Command,
    attachments::{
        Files,
        receipts::{ReceiptLookup, identified_delivery},
    },
};
use vessel_app_view::composer::drafts::DraftKey;
use vessel_proto::{Delivered, Delivery, ProtocolVersion, timeline::PROMPT_RECEIPT_PROTOCOL};

mod workspace;
pub(super) use workspace::WorkspaceSelection;

#[cfg(test)]
impl Shell {
    pub(crate) fn fixture_reopened_lookup(
        &mut self,
        minimum: ProtocolVersion,
        cx: &mut Context<'_, Self>,
    ) {
        self.observe_prompt_at(Some(minimum), cx);
    }

    pub(crate) fn fixture_reopened_receipt(
        &mut self,
        lookup: &ReceiptLookup,
        accepted: Option<Delivered>,
        minimum: ProtocolVersion,
        cx: &mut Context<'_, Self>,
    ) {
        self.receipt_answered_at(lookup, accepted, Some(minimum), cx);
    }
}

impl Shell {
    /// An explicit reopen may ask again even at an unchanged connection.
    pub(crate) fn observe_reopened_prompt(&mut self, cx: &mut Context<'_, Self>) {
        self.areas.composer.local.lookup = None;
        self.areas.composer.local.workspace_selected = None;
        self.observe_prompt_on_admission(cx);
    }

    /// A changed Fleet admission rotates the lookup, without polling.
    pub(crate) fn observe_prompt_on_admission(&mut self, cx: &mut Context<'_, Self>) {
        self.observe_prompt_at(PROMPT_RECEIPT_PROTOCOL, cx);
    }

    fn observe_prompt_at(&mut self, minimum: Option<ProtocolVersion>, cx: &mut Context<'_, Self>) {
        let Some(lookup) = self.captured_lookup(minimum) else {
            return;
        };
        if self.areas.composer.local.lookup.as_ref() == Some(&lookup) {
            return;
        }
        self.areas.composer.local.lookup = Some(lookup.clone());
        self.command(Command::Files(Files::ObservePrompt(Box::new(lookup))));
        cx.notify();
    }

    fn captured_lookup(&self, minimum: Option<ProtocolVersion>) -> Option<ReceiptLookup> {
        if self.route != crate::routes::Route::Session {
            return None;
        }
        let local = &self.areas.composer.local;
        let (prompt, connection) = if let Some(selection) = &local.workspace_selected {
            let prompt = self.workspace_pending_prompt(selection.reference)?;
            let source = prompt.workspace.as_ref()?;
            if !selection.matches(source)
                || local
                    .workspace_accepted
                    .contains(&(prompt.node, prompt.session))
            {
                return None;
            }
            (prompt, self.workspace_receipt_connection(source)?)
        } else {
            let open = self.areas.session.open.as_ref()?;
            let binding = open.binding.as_ref()?;
            let connection = self.attachment_connection_for_open(&binding.host, open.session)?;
            let prompt = local.prompts.get(&(binding.address.node, open.session))?;
            if let Some(source) = &prompt.workspace
                && source.machine.as_str() != connection.machine().as_str()
            {
                return None;
            }
            (prompt, connection)
        };
        let protocol = self.fleet.protocol_of(connection.machine().as_str())?;
        let _delivery = identified_delivery(Delivery::Start, protocol, minimum)?;
        Some(ReceiptLookup {
            connection,
            request: prompt.lookup()?,
        })
    }

    pub(super) fn reopened_prompt_for(&self, target: DraftKey) -> Option<&PendingPrompt> {
        match target {
            DraftKey::New => None,
            DraftKey::Workspace {
                node,
                workspace,
                draft,
            } => self.workspace_pending_prompt(vessel_app_view::layout::WorkspaceDraftRef {
                node,
                workspace,
                draft,
            }),
            DraftKey::Session { session } => {
                let binding = self.areas.session.open.as_ref()?.binding.as_ref()?;
                (binding.address.session == session).then(|| {
                    self.areas
                        .composer
                        .local
                        .prompts
                        .get(&(binding.address.node, session))
                })?
            }
        }
    }

    pub(crate) fn attachment_receipt_answered(
        &mut self,
        lookup: &ReceiptLookup,
        accepted: Option<Delivered>,
        cx: &mut Context<'_, Self>,
    ) {
        self.receipt_answered_at(lookup, accepted, PROMPT_RECEIPT_PROTOCOL, cx);
    }

    fn receipt_answered_at(
        &mut self,
        lookup: &ReceiptLookup,
        accepted: Option<Delivered>,
        minimum: Option<ProtocolVersion>,
        cx: &mut Context<'_, Self>,
    ) {
        if accepted != Some(Delivered::Started)
            || self.areas.composer.local.lookup.as_ref() != Some(lookup)
            || self.captured_lookup(minimum).as_ref() != Some(lookup)
        {
            return;
        }
        self.finish_attachment_observation(lookup, cx);
    }

    fn finish_attachment_observation(
        &mut self,
        lookup: &ReceiptLookup,
        cx: &mut Context<'_, Self>,
    ) {
        let key = (lookup.connection.node(), lookup.request.request.session);
        if self
            .areas
            .composer
            .local
            .prompts
            .get(&key)
            .is_some_and(|prompt| prompt.workspace.is_some())
        {
            let _changed = self.areas.composer.local.workspace_accepted.insert(key);
            cx.notify();
            return;
        }
        // Reopen already separated the old submitted version. Clearing
        // the ordinary field now could erase an edit made during the read.
        drop(self.areas.composer.local.prompts.remove(&key));
        self.local_files_changed(cx);
        cx.notify();
    }
}

#[cfg(test)]
mod tests;
