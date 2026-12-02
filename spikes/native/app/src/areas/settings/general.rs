//! General, as Paseo's (`screens/settings-screen.tsx` `GeneralSection`
//! and `screens/settings/general/sending-section.tsx` `SendingSection`):
//! the "General" section (Language and first-run setup), the "Sending" section (the send
//! shortcut, and the default send with a hint for the value in effect);
//! then where the preferences are kept, which Paseo has not.
//!
//! [Decision Log]
//! - Purpose: Paseo's General, section for section, label for label.
//! - Choice: Paseo's two sections and `SettingsSelect` rows (the kit's
//!   select). The send shortcut has no hint, as Paseo's; the default
//!   send's hint is the conversation track's sentence for what the value
//!   does in Vessel (it falls back where Paseo's alternate key and steer
//!   differ). The default send's list is in Paseo's order (Interrupt,
//!   Steer, Queue; `choices.rs`).
//! - First-run setup uses the same walkthrough as desktop startup.
//! - Difference: "Kept" is Vessel's own: where the preferences are kept,
//!   and why they last this launch only when no file can hold them (the
//!   page's banner folded into a row; Paseo keeps its settings in the
//!   browser's storage and says nothing).

use vessel_app_kit::select;
use vessel_app_kit::ui::{
    AnyElement, Context, Div, FluentBuilder as _, InteractiveElement as _, IntoElement as _,
    ParentElement as _, SharedString, StatefulInteractiveElement as _, Styled as _, div,
};
use vessel_app_kit::{Tokens, Type, TypeExt as _, outline_button, settings};
use vessel_app_view::prefs::Kept;

use super::applied;
use super::choices::{self, List};
use crate::shell::Shell;

/// The General page.
pub(crate) fn render(
    shell: &Shell,
    tokens: &Tokens,
    compact: bool,
    cx: &mut Context<'_, Shell>,
) -> AnyElement {
    let words = shell.words.general();
    let direction = shell.reading_direction();
    let composer = &shell.prefs.settings.composer;
    let general = settings::card(tokens)
        .child(super::language::row(shell, tokens, compact, cx))
        .children(crate::areas::onboarding::general_row(
            shell, tokens, compact, cx,
        ));
    // Each row once the composer reads its value (`super::applied`). The
    // send shortcut only where keyboard shortcuts are (Paseo's
    // `useKeyboardShortcutsAvailable`: not on a compact layout).
    let send_shown = applied(List::Send) && !compact;
    let sending = settings::card(tokens)
        .when(send_shown, |card| {
            card.child(
                settings::row_at(
                    SharedString::new_static(words.send_shortcut()),
                    None,
                    None,
                    Some(select_for(
                        List::Send,
                        words.send_shortcut(),
                        shell,
                        compact,
                        tokens,
                        cx,
                    )),
                    true,
                    compact,
                    tokens,
                )
                .map(|row| settings::reading_row(row, direction)),
            )
        })
        .when(applied(List::Delivery), |card| {
            card.child(
                settings::row_at(
                    SharedString::new_static(words.default_send()),
                    Some(SharedString::new_static(
                        words.delivery_note(composer.delivery),
                    )),
                    None,
                    Some(select_for(
                        List::Delivery,
                        words.default_send(),
                        shell,
                        compact,
                        tokens,
                        cx,
                    )),
                    !send_shown,
                    compact,
                    tokens,
                )
                .map(|row| settings::reading_row(row, direction)),
            )
        });
    let shown = send_shown || applied(List::Delivery);
    div()
        .flex()
        .flex_col()
        .child(settings::reading_section(
            SharedString::new_static(words.title()),
            general,
            None,
            direction,
            tokens,
        ))
        .when(shown, |page| {
            page.child(settings::reading_section(
                SharedString::new_static(words.sending()),
                sending,
                None,
                direction,
                tokens,
            ))
        })
        .child(kept_section(shell, tokens, compact, cx))
        .into_any_element()
}

fn kept_section(shell: &Shell, tokens: &Tokens, compact: bool, cx: &mut Context<'_, Shell>) -> Div {
    let words = shell.words.general();
    let kept = &shell.prefs.kept;
    // The file's path under the note, its copy at the right (as About's log
    // file); this launch only, said with why.
    let control = match kept {
        Kept::File { path } => {
            let copied = path.clone();
            let copy = outline_button(
                "settings-copy-prefs-path",
                SharedString::new_static(shell.words.update().copy_path()),
                true,
                tokens,
            )
            .on_click(cx.listener(move |shell, _event, _window, cx| {
                shell.copy_preferences_path(&copied, cx);
            }));
            copy.into_any_element()
        }
        Kept::ThisLaunch { .. } => div()
            .flex_shrink_0()
            .type_(Type::Body)
            .text_color(tokens.neutral.foreground_muted)
            .child(SharedString::new_static(words.this_launch()))
            .into_any_element(),
    };
    let kept_card = settings::card(tokens)
        .child(settings::row_at(
            SharedString::new_static(words.preferences()),
            Some(shell.areas.settings.general.hint.clone()),
            None,
            Some(control),
            true,
            compact,
            tokens,
        ))
        .children(super::store::actions(shell, tokens, compact, cx));
    settings::section(words.kept(), kept_card, tokens)
}

/// The select for `list`, opening its list on a click.
pub(crate) fn select_for(
    list: List,
    field: &str,
    shell: &Shell,
    compact: bool,
    tokens: &Tokens,
    cx: &mut Context<'_, Shell>,
) -> AnyElement {
    let state = &shell.areas.settings;
    let label = if list == List::Delivery {
        choices::delivery_label(shell)
    } else {
        choices::label(list, shell).into()
    };
    let name = shell.words.select_field_name(field, label.as_ref());
    select::trigger(
        gpui::ElementId::Name(format!("settings-select-{list:?}").into()),
        select::Label::new(label, name).in_direction(shell.reading_direction()),
        state.anchors.of(list),
        state.showing() == Some(list),
        true,
        compact,
        tokens,
    )
    .when(list == List::Display, |trigger| {
        trigger
            .focusable()
            .tab_stop(true)
            .debug_selector(|| "settings-chat-display".to_owned())
    })
    .on_click(cx.listener(move |shell, _event, window, cx| {
        shell.open_list(list, window, cx);
    }))
    .into_any_element()
}
