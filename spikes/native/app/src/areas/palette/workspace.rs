//! Parent query and result identity survive a visit to Workspace actions.
//! A stale captured workspace can still go Back, but cannot run its leaves.

use super::{Entry, ids};
use crate::{areas::layout, routes::Route, shell::Shell};
use vessel_app_kit::{
    ButtonKind, ButtonState, Tokens, button_with_kind,
    theme::spacing::S2,
    ui::{
        AnyElement, Context, IntoElement as _, ParentElement as _, StatefulInteractiveElement as _,
        Styled as _, Window, div, px,
    },
};
use vessel_app_view::palette::{WorkspaceAction, WorkspaceSelection, palette_groups};

pub(super) struct Page {
    selection: WorkspaceSelection,
    parent_query: String,
    parent_result: Option<String>,
}

pub(super) fn selected(shell: &Shell) -> Option<WorkspaceSelection> {
    if shell.route != Route::Session {
        return None;
    }
    let open = shell.areas.session.open.as_ref()?;
    let binding = open.binding.as_ref()?;
    let machine = shell
        .fleet
        .machines
        .iter()
        .find(|machine| machine.name == binding.host.as_str())?;
    let connection = machine.connection_context()?;
    (open.session == binding.address.session
        && open.machine == binding.host.as_str()
        && connection.node() == binding.address.node)
        .then_some(WorkspaceSelection {
            connection,
            session: open.session,
        })
}

impl Page {
    pub(super) fn entries(&self, shell: &Shell) -> Vec<Entry> {
        if selected(shell).as_ref() != Some(&self.selection) {
            return Vec::new();
        }
        [WorkspaceAction::CopyPath, WorkspaceAction::Scripts]
            .into_iter()
            .filter(|action| available(shell, *action))
            .map(|action| {
                let label = match action {
                    WorkspaceAction::CopyPath => shell.words.layout().copy_workspace_path(),
                    WorkspaceAction::Scripts => shell.words().labels().scripts_and_services,
                };
                Entry::workspace_action(self.selection.clone(), action, label)
            })
            .collect()
    }
}

fn available(shell: &Shell, action: WorkspaceAction) -> bool {
    match action {
        WorkspaceAction::CopyPath => layout::workspace_path(shell).is_some(),
        WorkspaceAction::Scripts => layout::current_key(shell).is_ok(),
    }
}

pub(super) fn action_current(
    shell: &Shell,
    target: &WorkspaceSelection,
    action: WorkspaceAction,
) -> bool {
    shell
        .areas
        .palette
        .page
        .as_ref()
        .is_some_and(|page| &page.selection == target)
        && selected(shell).as_ref() == Some(target)
        && available(shell, action)
}

impl Shell {
    pub(super) fn palette_workspace(
        &mut self,
        selection: WorkspaceSelection,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        if self.areas.palette.page.is_some() || selected(self).as_ref() != Some(&selection) {
            return;
        }
        let all = self.palette_all();
        let palette = &mut self.areas.palette;
        let groups = palette_groups(&all, &palette.query);
        let parent_result = palette.cursor.resolved(&ids(&groups)).map(str::to_owned);
        palette.page = Some(Page {
            selection,
            parent_query: std::mem::take(&mut palette.query),
            parent_result,
        });
        palette.cursor.reset();
        palette.search.clear(window, cx);
        palette.search.focus(window, cx);
        self.reveal_palette_selection();
        cx.notify();
    }

    pub(super) fn palette_parent(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        let Some(page) = self.areas.palette.page.take() else {
            return;
        };
        let all = self.palette_all();
        let palette = &mut self.areas.palette;
        palette.query = page.parent_query;
        let groups = palette_groups(&all, &palette.query);
        palette.cursor.restore(page.parent_result, &ids(&groups));
        palette.search.set_text(&palette.query, window, cx);
        palette.search.focus(window, cx);
        self.reveal_palette_selection();
        cx.notify();
    }

    pub(super) fn run_workspace_palette_action(
        &mut self,
        action: WorkspaceAction,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        match action {
            WorkspaceAction::CopyPath => self.copy_workspace_path(cx),
            WorkspaceAction::Scripts => self.open_scripts(window, cx),
        }
    }
}

pub(super) fn search_with_back(
    shell: &Shell,
    tokens: &Tokens,
    cx: &mut Context<'_, Shell>,
) -> AnyElement {
    let search = shell.areas.palette.search.bare(tokens, cx);
    if shell.areas.palette.page.is_none() {
        return search;
    }
    let back = button_with_kind(
        "palette-page-back",
        shell.words.shortcuts().back(),
        ButtonKind::Ghost,
        ButtonState::Enabled,
        tokens,
    )
    .on_click(cx.listener(|shell, _event, window, cx| shell.palette_parent(window, cx)));
    #[cfg(test)]
    let back = vessel_app_kit::ui::InteractiveElement::debug_selector(back, || {
        "palette-page-back".to_owned()
    });
    div()
        .flex()
        .flex_col()
        .gap(px(S2))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(S2))
                .child(back)
                .child(shell.words.layout().workspace_actions().to_owned()),
        )
        .child(search)
        .into_any_element()
}

#[cfg(test)]
mod tests;
