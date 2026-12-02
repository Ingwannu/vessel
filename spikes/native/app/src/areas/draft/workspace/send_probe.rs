//! Test-only input trace for a painted control whose selector does not establish hit-testing.
use crate::shell::Shell;
use vessel_app_kit::ui::{Context, Div, InteractiveElement as _, Stateful};
use vessel_app_view::layout::WorkspaceDraftRef;

#[derive(Default)]
pub(super) struct State {
    down: bool,
    up: bool,
    activated: bool,
}

pub(super) fn activated(shell: &mut Shell) {
    shell.areas.draft.workspace_drafts.send_probe.activated = true;
}

/// Record delivery of real pointer events without changing their propagation.
pub(super) fn observe(button: Stateful<Div>, cx: &mut Context<'_, Shell>) -> Stateful<Div> {
    button
        .debug_selector(|| "workspace-draft-send".to_owned())
        .on_mouse_down(
            gpui::MouseButton::Left,
            cx.listener(|shell, _, _, _| {
                shell.areas.draft.workspace_drafts.send_probe.down = true;
            }),
        )
        .on_mouse_up(
            gpui::MouseButton::Left,
            cx.listener(|shell, _, _, _| {
                shell.areas.draft.workspace_drafts.send_probe.up = true;
            }),
        )
}

impl Shell {
    /// Consume the real pointer-down, pointer-up, and activation observations.
    pub(crate) fn take_workspace_send_probe(&mut self) -> (bool, bool, bool) {
        let State {
            down,
            up,
            activated,
        } = std::mem::take(&mut self.areas.draft.workspace_drafts.send_probe);
        (down, up, activated)
    }

    /// Report an application refusal if the Send callback got as far as admission.
    pub(crate) fn workspace_send_refusal(&self, reference: WorkspaceDraftRef) -> Option<&str> {
        self.areas
            .draft
            .workspace_drafts
            .entries
            .get(&(reference.workspace_key(), reference.draft))?
            .error
            .as_deref()
    }
}
