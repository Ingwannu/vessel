//! Manual disclosure of the selected machine's current connection error.

use vessel_app_kit::alert::{self, Content};
use vessel_app_kit::breakpoint::TOUCH_TARGET;
use vessel_app_kit::theme::spacing;
use vessel_app_kit::ui::{
    Context, Div, FluentBuilder as _, InteractiveElement as _, IntoElement as _,
    ParentElement as _, StatefulInteractiveElement as _, Styled as _, div, px,
};
use vessel_app_kit::{Tokens, outline_button};
use vessel_app_view::connection::MachineKey;
use vessel_app_view::settings::Section;
use vessel_app_view::{Machine, Reach};

use crate::{routes::Route, shell::Shell};

const DETAILS: &str = "settings-connection-details";
const REASON: &str = "settings-last-connection-error";

fn shows_detail(machine: &Machine, shell: &Shell) -> bool {
    shell
        .areas
        .settings
        .overview
        .detail_for
        .as_ref()
        .is_some_and(|shown| shown.as_str() == machine.name)
}

fn toggle_detail(shell: &mut Shell, key: &MachineKey, section: Section) -> bool {
    // An event from an earlier frame must not expose a different host's error.
    let settings = &shell.areas.settings;
    if shell.route != Route::Settings || settings.section != section {
        return false;
    }
    let Some(machine) = super::super::choices::chosen_machine(shell) else {
        return false;
    };
    if machine.name != key.as_str()
        || !matches!(&machine.reach, Reach::Unreachable(why) if !why.trim().is_empty())
    {
        return false;
    }
    shell.areas.settings.overview.detail_for = if shows_detail(machine, shell) {
        None
    } else {
        Some(key.clone())
    };
    true
}

/// The Overview and Connections alert. The transport detail is already
/// available in desktop tooltips. An explicit tap serves the compact view.
pub(in crate::areas::settings) fn unreachable(
    machine: &Machine,
    shell: &Shell,
    tokens: &Tokens,
    compact: bool,
    cx: &mut Context<'_, Shell>,
) -> Option<Div> {
    let Reach::Unreachable(why) = &machine.reach else {
        return None;
    };
    let open = shows_detail(machine, shell);
    let action = (!why.trim().is_empty()).then(|| {
        let key = MachineKey::from_book(&machine.name);
        let section = shell.areas.settings.section;
        outline_button(DETAILS, shell.t.details, true, tokens)
            .debug_selector(|| DETAILS.to_owned())
            .aria_expanded(open)
            .when(compact, |button| button.min_h(px(TOUCH_TARGET)))
            .on_click(cx.listener(move |shell, _, _, cx| {
                if toggle_detail(shell, &key, section) {
                    cx.notify();
                }
            }))
            .into_any_element()
    });
    let description = if open && action.is_some() {
        div()
            .id(REASON)
            .debug_selector(|| REASON.to_owned())
            .child(why.clone())
            .into_any_element()
    } else {
        shell
            .words
            .shell_nav()
            .unreachable_hint()
            .into_any_element()
    };
    Some(div().mb(px(spacing::S6)).child(alert::alert(
        Content {
            title: Some(shell.t.lang.overview().unreachable.into()),
            description: Some(description),
            action,
        },
        alert::Variant::Error,
        alert::Size::Small,
        tokens,
    )))
}

#[cfg(test)]
mod tests;
