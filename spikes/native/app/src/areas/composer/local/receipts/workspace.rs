//! A recovered first message belongs to one durable workspace tab and edit.

use super::{PendingPrompt, Shell};
use vessel_app_kit::ui::{Context, Window};
use vessel_app_link::attachments::receipts::WorkspacePromptSource;
use vessel_app_view::{
    composer::tray::Origin,
    layout::{LayoutKey, TabId, WorkspaceDraftRef},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(in super::super) struct WorkspaceSelection {
    pub(super) reference: WorkspaceDraftRef,
    layout: LayoutKey,
    tab: TabId,
}

impl WorkspaceSelection {
    pub(super) fn matches(&self, source: &WorkspacePromptSource) -> bool {
        self.reference == source.target && self.layout == source.layout && self.tab == source.tab
    }
}

impl Shell {
    pub(super) fn workspace_pending_prompt(
        &self,
        target: WorkspaceDraftRef,
    ) -> Option<&PendingPrompt> {
        let local = &self.areas.composer.local;
        local
            .prompts
            .values()
            .filter(|prompt| {
                prompt
                    .workspace
                    .as_ref()
                    .is_some_and(|source| source.target == target)
            })
            .min_by_key(|prompt| {
                local
                    .workspace_accepted
                    .contains(&(prompt.node, prompt.session))
            })
    }

    pub(crate) fn settle_reopened_workspace_receipt(
        &mut self,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        if !self
            .areas
            .composer
            .local
            .prompts
            .values()
            .any(|prompt| prompt.workspace.is_some())
        {
            self.areas.composer.local.workspace_selected = None;
            return;
        }
        let selected = self.workspace_receipt_selection(window);
        let projection = selected
            .as_ref()
            .map(|(reference, layout, plan)| WorkspaceSelection {
                reference: *reference,
                layout: layout.clone(),
                tab: plan.tab(),
            });
        if self.areas.composer.local.workspace_selected != projection {
            self.areas.composer.local.workspace_selected = projection;
            self.areas.composer.local.lookup = None;
        }
        let Some((reference, host, close)) = selected else {
            return;
        };
        let Some(prompt) = self.workspace_pending_prompt(reference) else {
            return;
        };
        let identity = (prompt.node, prompt.session);
        if !self
            .areas
            .composer
            .local
            .workspace_accepted
            .contains(&identity)
        {
            self.observe_prompt_on_admission(cx);
            return;
        }
        let Some(source) = prompt.workspace.as_ref() else {
            return;
        };
        if source.layout != host
            || source.tab != close.tab()
            || self.workspace_receipt_connection(source).is_none()
        {
            return;
        }
        let same_edit = self.workspace_prompt_matches_current_edit(prompt, cx);
        drop(self.areas.composer.local.prompts.remove(&identity));
        let _accepted = self
            .areas
            .composer
            .local
            .workspace_accepted
            .remove(&identity);
        if same_edit {
            self.layout_close_settled(&host, &close, Ok(()), cx);
        }
        self.local_files_changed(cx);
        cx.notify();
    }

    fn workspace_prompt_matches_current_edit(
        &self,
        prompt: &PendingPrompt,
        cx: &Context<'_, Self>,
    ) -> bool {
        let key = prompt.draft_key();
        let composer = &self.areas.composer;
        let same_text = match prompt.draft_at {
            Some(at) => composer.drafts.capture(key, &prompt.text) == Some(at),
            None => prompt.text.is_empty() && composer.drafts.text(key).is_empty(),
        };
        let items = composer.trays.get(key).map_or(&[][..], |tray| tray.items());
        same_text
            && !self.composer_has_context(key)
            && self
                .composer_field(key)
                .is_some_and(|field| field.text(cx) == prompt.text)
            && items.len() == prompt.files.len()
            && items.iter().all(|item| {
                matches!(&item.origin, Origin::Stored(file)
                if prompt.files.contains(&file.record))
            })
    }
}
