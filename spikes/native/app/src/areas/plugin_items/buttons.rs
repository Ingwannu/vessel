//! Workspace header and composer actions use the registry membership and the existing
//! plugin link. Both paint and selection resolve the same catalog.

#[cfg(test)]
use vessel_app_kit::ui::InteractiveElement as _;
use vessel_app_kit::ui::{
    AnyElement, Context, ElementId, IntoElement as _, StatefulInteractiveElement as _, Window,
};
use vessel_app_kit::{ButtonKind, ButtonState, ControlSizing, Tokens, button_with_kind_at};
use vessel_app_view::Reach;
use vessel_app_view::board::RunsIn;
use vessel_app_view::composer::drafts::DraftKey;
use vessel_app_view::devices::MachineKey;
use vessel_app_view::plugins::{ButtonScope, ButtonSlot, PluginRun};
use vessel_proto::plugins::ContributionAddress;

use crate::routes::Route;
use crate::shell::Shell;

impl Shell {
    fn plugin_button_scope(&self) -> Option<ButtonScope> {
        let open = self
            .areas
            .session
            .open
            .as_ref()
            .filter(|_| self.route == Route::Session)?;
        let machine = self
            .fleet
            .machines
            .iter()
            .find(|machine| machine.name == open.machine)?;
        let node = machine.node?;
        if machine.reach != Reach::Online
            || open
                .binding
                .as_ref()
                .is_some_and(|binding| binding.address.node != node)
        {
            return None;
        }
        let card = machine
            .sessions
            .iter()
            .find(|card| card.session == open.session)?;
        let workspace =
            self.areas
                .labels
                .workspace_of(&open.machine, open.session, card.member_project())?;
        Some(ButtonScope {
            machine: MachineKey::from_book(&open.machine),
            node,
            workspace,
            project: card.detail.runs_in.map(RunsIn::project)?,
            worktree: card.detail.worktree,
        })
    }

    fn plugin_button_slot_is_current(&self, slot: ButtonSlot) -> bool {
        match slot {
            ButtonSlot::Header => true,
            ButtonSlot::Composer(session) => {
                self.composer_current_target() == Some(DraftKey::Session { session })
                    && !self.conversation_cannot_resume()
            }
        }
    }

    fn select_scoped_plugin_button(
        &mut self,
        slot: ButtonSlot,
        captured: &ButtonScope,
        address: &ContributionAddress,
        expected: &PluginRun,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        if self.plugin_button_scope().as_ref() != Some(captured)
            || !self.plugin_button_slot_is_current(slot)
        {
            return;
        }
        let run = self
            .areas
            .plugin_catalogs
            .scoped_buttons(captured, slot)
            .into_iter()
            .find(|button| &button.address == address)
            .and_then(|button| button.run)
            .filter(|current| current == expected);
        match run {
            Some(PluginRun::Invoke(call)) => self.run_plugin_call(call),
            Some(PluginRun::Open(at)) => self.open_plugin_screen(at, window, cx),
            None => {}
        }
    }
}

/// Buttons displayed in the native workspace header, in declaration order.
pub(crate) fn header(
    shell: &Shell,
    tokens: &Tokens,
    sizing: ControlSizing,
    cx: &mut Context<'_, Shell>,
) -> Vec<AnyElement> {
    buttons(shell, ButtonSlot::Header, tokens, sizing, cx)
}

/// Pills declared for the selected agent in the existing session composer.
pub(crate) fn composer(
    shell: &Shell,
    tokens: &Tokens,
    sizing: ControlSizing,
    cx: &mut Context<'_, Shell>,
) -> Vec<AnyElement> {
    let Some(DraftKey::Session { session }) = shell.composer_current_target() else {
        return Vec::new();
    };
    buttons(shell, ButtonSlot::Composer(session), tokens, sizing, cx)
}

fn buttons(
    shell: &Shell,
    slot: ButtonSlot,
    tokens: &Tokens,
    sizing: ControlSizing,
    cx: &mut Context<'_, Shell>,
) -> Vec<AnyElement> {
    let Some(scope) = shell
        .plugin_button_scope()
        .filter(|_| shell.plugin_button_slot_is_current(slot))
    else {
        return Vec::new();
    };
    shell
        .areas
        .plugin_catalogs
        .scoped_buttons(&scope, slot)
        .into_iter()
        .map(|button| {
            let key = format!(
                "plugin-{}-{}:{}",
                match slot {
                    ButtonSlot::Header => "header",
                    ButtonSlot::Composer(_) => "composer",
                },
                button.address.installation.plugin,
                button.address.contribution,
            );
            #[cfg(test)]
            let selector = key.clone();
            let id = ElementId::Name(key.into());
            let state = if button.run.is_some() {
                ButtonState::Enabled
            } else {
                ButtonState::Disabled
            };
            let element = button_with_kind_at(
                id,
                button.title.to_owned(),
                ButtonKind::Ghost,
                state,
                sizing,
                tokens,
            );
            #[cfg(test)]
            let element = element.debug_selector(move || selector.clone());
            let Some(expected) = button.run else {
                return element.into_any_element();
            };
            let captured = scope.clone();
            let address = button.address;
            element
                .on_click(cx.listener(move |shell, _event, window, cx| {
                    shell.select_scoped_plugin_button(
                        slot, &captured, &address, &expected, window, cx,
                    );
                }))
                .into_any_element()
        })
        .collect()
}

#[cfg(test)]
mod tests;
