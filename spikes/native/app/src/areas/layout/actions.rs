//! Typed entry points shared by the tab rail, menu and sole shortcut registry.
use super::{mode, with_layout};
use crate::shell::Shell;
use vessel_app_kit::ui::{Context, Window};
use vessel_app_view::layout::{
    AgentRole, CloseApproval, CloseEffect, ClosePlan, LayoutAction, LayoutError, Modified,
    OpenIntent, Pane, PaneId, Placement, Position, TabId, Target,
};

impl Shell {
    /// Panel owners open resources without owning layout or creating tab RPCs.
    pub(crate) fn layout_open_target(
        &mut self,
        workspace: &vessel_app_view::layout::LayoutKey,
        target: Target,
        intent: OpenIntent,
        placement: Placement,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) -> Result<TabId, LayoutError> {
        let layout_mode = mode(window);
        self.update_layout(
            workspace,
            |layout| layout.open(target, intent, placement, AgentRole::Unknown, layout_mode),
            cx,
        )
    }

    /// Feature owners can apply only validated local operations, bound to their
    /// captured workspace. No panel receives the underlying book or raw fields.
    pub(crate) fn update_layout<T>(
        &mut self,
        workspace: &vessel_app_view::layout::LayoutKey,
        change: impl FnOnce(&mut vessel_app_view::layout::Layout) -> Result<T, LayoutError>,
        cx: &mut Context<'_, Self>,
    ) -> Result<T, LayoutError> {
        #[cfg(test)]
        let before = super::registry::retirement::Before::layout(self, workspace);
        let result = super::with_layout_at(self, workspace, change);
        #[cfg(test)]
        if result.is_ok() {
            self.layout_retired(before, super::registry::retirement::Source::Local, cx);
        }
        self.layout_result(result.as_ref().map(|_| ()).map_err(|error| *error), cx);
        result
    }
    /// Only the shared shortcut listener translates key chords into these actions.
    pub(crate) fn run_layout_action(
        &mut self,
        action: LayoutAction,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) -> bool {
        if self.route != crate::routes::Route::Session || self.areas.session.open.is_none() {
            return false;
        }
        let result = match action {
            LayoutAction::NewTab => match super::key(self) {
                Ok(workspace) => self
                    .layout_open_target(
                        &workspace,
                        Target::NewTab,
                        OpenIntent::New,
                        Placement::Focused,
                        window,
                        cx,
                    )
                    .map(|tab| {
                        // Paseo's panel takes the keys as it opens in the
                        // pane in use: its first row (TRACKER 336).
                        let owner = super::new_tab::Owner::Tab(workspace.clone(), tab);
                        self.new_tab_take_keys(owner, None, window, cx);
                    }),
                Err(error) => Err(error),
            },
            LayoutAction::Split(position) => with_layout(self, |layout| {
                layout
                    .split(layout.focused_pane(), position, mode(window))
                    .map(|_| ())
            }),
            LayoutAction::Focus(direction) => {
                with_layout(self, |layout| layout.focus_neighbor(direction))
            }
            LayoutAction::Move(direction) => {
                with_layout(self, |layout| layout.move_neighbor(direction, mode(window)))
            }
            LayoutAction::StepTab(direction) => {
                self.select_in_layout(|layout| layout.step_tab(direction), window, cx)
            }
            LayoutAction::JumpTab(index) => {
                self.select_in_layout(|layout| layout.jump_tab(index), window, cx)
            }
            LayoutAction::Close(scope) => {
                let plans = with_layout(self, |layout| {
                    let tab = layout
                        .root()
                        .panes()
                        .into_iter()
                        .find(|pane| pane.id() == layout.focused_pane())
                        .and_then(Pane::focused);
                    tab.map_or_else(|| Ok(Vec::new()), |tab| layout.close_plans(tab, scope))
                });
                match plans {
                    // One terminal tab: its owner asks first (TRACKER 342).
                    Ok(plans) if crate::areas::terminal_tabs::closes_terminal(scope, &plans) => {
                        match (super::key(self), plans.into_iter().next()) {
                            (Ok(workspace), Some(plan)) => {
                                self.terminal_tab_ask_close(workspace, plan, window, cx);
                                Ok(())
                            }
                            (Err(error), _) => Err(error),
                            (Ok(_), None) => Err(LayoutError::InvalidState),
                        }
                    }
                    Ok(plans) => self.layout_close_plans(plans, window, cx),
                    Err(error) => Err(error),
                }
            }
            LayoutAction::ClosePane => with_layout(self, |layout| {
                layout.close_empty_pane(layout.focused_pane())
            }),
            LayoutAction::ToggleFocus => {
                let pane = with_layout(self, |layout| Ok(layout.focused_pane()));
                match pane {
                    Ok(pane) => {
                        if let Ok(workspace) = super::key(self) {
                            let selected = (workspace, pane);
                            if self.areas.layout.maximized.as_ref() == Some(&selected) {
                                self.layout_exit_focus(cx);
                            } else {
                                self.areas.layout.maximized = Some(selected);
                            }
                        }
                        Ok(())
                    }
                    Err(error) => Err(error),
                }
            }
        };
        self.layout_result(result, cx);
        true
    }
    pub(super) fn layout_select(
        &mut self,
        tab: TabId,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) -> bool {
        let result =
            self.select_in_layout(|layout| layout.select(tab).map(|()| Some(tab)), window, cx);
        self.layout_result(result, cx);
        result.is_ok()
    }
    pub(super) fn layout_split(
        &mut self,
        pane: PaneId,
        position: Position,
        window: &Window,
        cx: &mut Context<'_, Self>,
    ) {
        let result = with_layout(self, |layout| {
            layout.split(pane, position, mode(window)).map(|_| ())
        });
        self.layout_result(result, cx);
    }
    pub(super) fn layout_drop(
        &mut self,
        tab: TabId,
        pane: PaneId,
        position: Position,
        window: &Window,
        cx: &mut Context<'_, Self>,
    ) {
        let result = with_layout(self, |layout| {
            layout.drop_tab(tab, pane, position, mode(window))
        });
        self.layout_result(result, cx);
    }
    /// Async owners call only after resource confirmation/RPC acknowledgement.
    pub(crate) fn layout_close_settled(
        &mut self,
        key: &vessel_app_view::layout::LayoutKey,
        plan: &ClosePlan,
        result: Result<(), LayoutError>,
        cx: &mut Context<'_, Self>,
    ) {
        super::initialized(self);
        #[cfg(test)]
        let before = super::registry::retirement::Before::layout(self, key);
        let draft = plan.target().workspace_draft(key);
        let result = result.and_then(|()| {
            if draft.is_some_and(|reference| !self.can_close_workspace_draft(reference)) {
                return Err(LayoutError::InvalidState);
            }
            let mut book = self.areas.layout.book.borrow_mut();
            let layout = book
                .as_mut()
                .and_then(|book| book.get_mut(key))
                .ok_or(LayoutError::InvalidState)?;
            layout.close_confirmed(plan, CloseApproval::LifecycleSettled)
        });
        if result.is_ok()
            && let Some(reference) = draft
        {
            self.close_workspace_draft(reference, cx);
        }
        #[cfg(test)]
        if result.is_ok() {
            self.layout_retired(before, super::registry::retirement::Source::Local, cx);
        }
        self.layout_result(result, cx);
    }
    fn layout_close_plans(
        &mut self,
        plans: Vec<ClosePlan>,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) -> Result<(), LayoutError> {
        // Until the concrete File owner joins this dispatcher, refusal must stay
        // handled even for cached Clean. It must never reach generic completion.
        if plans
            .iter()
            .any(|plan| matches!(plan.target(), Target::File { .. }))
        {
            return Err(LayoutError::UnsupportedHost);
        }
        if plans.iter().any(|plan| plan.effect() != CloseEffect::Local) {
            return Err(LayoutError::UnsupportedHost);
        }
        if plans.iter().any(|plan| plan.modified() == Modified::Dirty) {
            return Err(LayoutError::Modified);
        }
        let key = super::key(self)?;
        if plans.iter().any(|plan| {
            plan.target()
                .workspace_draft(&key)
                .is_some_and(|reference| !self.can_close_workspace_draft(reference))
        }) {
            return Err(LayoutError::InvalidState);
        }
        let selected = self.layout_selected_tab(&key, window).map(|(tab, _)| tab);
        for plan in plans {
            self.layout_close_settled(&key, &plan, Ok(()), cx);
        }
        if selected.is_some_and(|tab| !self.layout_tab_exists(&key, tab)) {
            self.restore_workspace_input(window, cx);
        }
        Ok(())
    }
}
