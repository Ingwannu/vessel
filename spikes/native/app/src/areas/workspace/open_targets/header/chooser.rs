//! Bind the chooser's open state to the workspace identity its trigger showed.

use vessel_app_kit::ui::{Context, Window};

use super::Shown;
use crate::shell::Shell;

impl Shell {
    /// The trigger may outlive its workspace as the selection changes.
    pub(super) fn toggle_editor_chooser(
        &mut self,
        shown: &Shown,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        if self.shown_workspace().as_ref() != Some(shown) {
            return;
        }
        let open = &mut self.areas.workspace.open;
        let same = open.chooser.is_open() && open.chooser_shown.as_ref() == Some(shown);
        open.chooser.close();
        open.chooser_shown = None;
        if !same {
            open.chooser_shown = Some(shown.clone());
            open.chooser.open(None, window, cx);
        }
        cx.notify();
    }
}
