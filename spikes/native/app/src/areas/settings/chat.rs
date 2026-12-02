//! Chat, as Paseo's (`screens/settings/chat/chat-section.tsx`): the
//! "Detail level" section with display, reasoning and outline choices.
//!
//! [Decision Log]
//! - Purpose: Paseo keeps how a chat reads in a section of its own; the
//!   display select moved here from Appearance, where the page had it.
//! - Choice: the same preference writer and disclosure as the chat. An
//!   explicit choice on a reasoning row takes precedence over its default.
//! - The outline enables the existing rail only where it fits. The
//!   display distinguishes folding work inside a turn from folding the turn.

use vessel_app_kit::ui::{
    AnyElement, Context, FluentBuilder as _, InteractiveElement as _, IntoElement as _,
    ParentElement as _, StatefulInteractiveElement as _, Window,
};
use vessel_app_kit::{Tokens, settings};
use vessel_app_view::prefs::{Panel, PreferenceChange};
use vessel_app_view::settings::Section;

use super::choices::List;
use super::general::select_for;
use crate::routes::Route;
use crate::shell::Shell;

const SHOW_OUTLINE_SETTING: bool = !cfg!(any(target_os = "android", target_os = "ios"));

/// The Chat page.
pub(crate) fn render(
    shell: &Shell,
    tokens: &Tokens,
    compact: bool,
    cx: &mut Context<'_, Shell>,
) -> AnyElement {
    let words = shell.words.chat();
    let expand = shell.prefs.settings.appearance.auto_expand_reasoning;
    let reasoning = settings::switch("chat-expand-reasoning", expand, true, compact, 0, tokens)
        .debug_selector(|| "chat-expand-reasoning".to_owned())
        .focusable()
        .tab_stop(true)
        .role(gpui::Role::Switch)
        .aria_label(words.expand_reasoning())
        .aria_toggled(if expand {
            gpui::Toggled::True
        } else {
            gpui::Toggled::False
        })
        .on_click(cx.listener(|shell, _, window, cx| shell.toggle_reasoning_default(window, cx)));
    let detail = settings::card(tokens)
        .child(settings::row_at(
            words.expand_reasoning(),
            Some(words.expand_reasoning_hint().into()),
            None,
            Some(reasoning.into_any_element()),
            true,
            compact,
            tokens,
        ))
        .child(settings::row_at(
            words.display(),
            Some(words.description().into()),
            None,
            Some(select_for(
                List::Display,
                words.display(),
                shell,
                compact,
                tokens,
                cx,
            )),
            !SHOW_OUTLINE_SETTING,
            compact,
            tokens,
        ))
        .when(SHOW_OUTLINE_SETTING, |card| {
            card.child(outline_row(shell, tokens, compact, cx))
        });
    settings::section(words.detail_level(), detail, tokens).into_any_element()
}

fn outline_row(
    shell: &Shell,
    tokens: &Tokens,
    compact: bool,
    cx: &mut Context<'_, Shell>,
) -> AnyElement {
    let words = shell.words.chat();
    let enabled = shell.prefs.settings.appearance.chat_outline == Panel::Shown;
    let control = settings::switch(
        "settings-chat-outline",
        enabled,
        true,
        compact,
        shell.areas.settings.outline_turns,
        tokens,
    )
    .aria_label(words.outline())
    .debug_selector(|| "settings-chat-outline".to_owned())
    .focusable()
    .tab_stop(true)
    .on_click(cx.listener(|shell, _, window, cx| {
        if shell.route == Route::Settings && shell.areas.settings.section == Section::Chat {
            let next = match shell.prefs.settings.appearance.chat_outline {
                Panel::Shown => Panel::Hidden,
                Panel::Hidden => Panel::Shown,
            };
            shell.prefer(&PreferenceChange::ChatOutline(next), window, cx);
        }
    }));
    settings::row_at(
        words.outline(),
        Some(words.outline_hint().into()),
        None,
        Some(control.into_any_element()),
        true,
        compact,
        tokens,
    )
    .into_any_element()
}

impl Shell {
    fn toggle_reasoning_default(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        if self.route == Route::Settings && self.areas.settings.section == Section::Chat {
            let expand = !self.prefs.settings.appearance.auto_expand_reasoning;
            self.prefer(&PreferenceChange::AutoExpandReasoning(expand), window, cx);
        }
    }
}

#[cfg(test)]
mod tests;
