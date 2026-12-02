//! Reenter the input that belongs to the selected tab in the shown layout.

use crate::{routes::Route, shell::Shell};
use vessel_app_kit::ui::{Context, Window};
use vessel_app_view::layout::{LayoutKey, TabId, Target};

impl Shell {
    /// The selected draft and exact tab close plan share the layout selection owner.
    pub(crate) fn workspace_receipt_selection(
        &self,
        window: &Window,
    ) -> Option<(
        vessel_app_view::layout::WorkspaceDraftRef,
        LayoutKey,
        vessel_app_view::layout::ClosePlan,
    )> {
        let host = super::key(self).ok()?;
        let (tab, target) = self.layout_selected_tab(&host, window)?;
        let reference = self.admitted_draft_panel(&host, &target)?;
        let close = super::read_layout(self, &host, |layout| layout.request_close(tab).ok())?;
        Some((reference, host, close))
    }

    /// The keyboard target follows the same focused pane or sheet that is painted.
    pub(crate) fn layout_selected_tab(
        &self,
        workspace: &LayoutKey,
        window: &Window,
    ) -> Option<(TabId, Target)> {
        if self.route != Route::Session || super::key(self).as_ref() != Ok(workspace) {
            return None;
        }
        super::read_layout(self, workspace, |layout| {
            let pane = super::queries::projected_pane(self, layout, workspace, window)
                .unwrap_or_else(|| layout.focused_pane());
            let tab = layout.sheets().last().map(|sheet| sheet.tab).or_else(|| {
                layout
                    .root()
                    .panes()
                    .into_iter()
                    .find(|leaf| leaf.id() == pane)?
                    .focused()
            })?;
            Some((tab, layout.tab(tab)?.target().clone()))
        })
    }

    /// Capture the original layout/tab pair before a workspace draft queues creation.
    pub(crate) fn selected_workspace_draft_close(
        &self,
        reference: vessel_app_view::layout::WorkspaceDraftRef,
        window: &Window,
    ) -> Option<(LayoutKey, vessel_app_view::layout::ClosePlan)> {
        let (selected, host, close) = self.workspace_receipt_selection(window)?;
        (selected == reference).then_some((host, close))
    }

    /// Restore the input of a retained selection after navigation or close.
    pub(crate) fn restore_workspace_input(
        &mut self,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let Ok(workspace) = super::key(self) else {
            return;
        };
        let selected = self.layout_selected_tab(&workspace, window);
        let terminal = selected.as_ref().and_then(|(_, target)| {
            if let Target::Terminal(id) = target {
                Some(*id)
            } else {
                None
            }
        });
        self.terminal_tab_queue_focus(&workspace, terminal);
        if let Some((_, target)) = selected.as_ref()
            && let Some(reference) = self.admitted_draft_panel(&workspace, target)
            && let Some(field) =
                self.workspace_draft_field(&reference.workspace_key(), reference.draft)
        {
            field.focus(window, cx);
            return;
        }
        if let Some((tab, Target::NewTab)) = selected {
            let owner = super::new_tab::Owner::Tab(workspace, tab);
            self.new_tab_take_keys(owner, None, window, cx);
        } else if let Some(open) = self.areas.session.open.as_ref()
            && selected.is_none_or(|(_, target)| target == Target::Agent(open.session))
        {
            if !open.structured {
                self.focus_terminal(window, cx);
            } else if open.archived_at.is_none() {
                self.areas.session.composer.focus(window, cx);
            } else {
                window.blur(cx);
            }
        } else {
            // The old input may still exist until the next frame. A retained
            // terminal claims focus only once its own visible panel is ready.
            window.blur(cx);
        }
    }
}
