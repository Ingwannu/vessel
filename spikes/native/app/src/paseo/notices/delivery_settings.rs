//! Desktop-local preferences for elected notifications.
use gpui::{
    App, Context, Div, IntoElement as _, ParentElement as _, SharedString,
    StatefulInteractiveElement as _,
};
use vessel_app_kit::{Tokens, outline_button, settings};
use vessel_app_link::paseo::notices::{Claims, Delivery, NoticeTopics};
use vessel_app_view::{
    localization::Translator,
    prefs::{NoticePlugin, PaseoNoticeSetting, PreferenceChange},
};

use super::{attention::Page, desktop};
use crate::paseo::settings::local_preferences;

pub(super) fn claims(topics: NoticeTopics, cx: &App) -> Claims {
    let Some(prefs) = desktop::preferences(cx) else {
        return Claims::default();
    };
    if !desktop::ready(cx) || !prefs.enabled(&PaseoNoticeSetting::System) {
        return Claims::default();
    }
    let eligible = |settings: &[PaseoNoticeSetting]| {
        if settings.iter().any(|setting| prefs.enabled(setting)) {
            Delivery::Elected
        } else {
            Delivery::Passive
        }
    };
    Claims {
        agents: eligible(&[
            PaseoNoticeSetting::AgentPermission,
            PaseoNoticeSetting::AgentError,
            PaseoNoticeSetting::AgentFinished,
        ]),
        terminals: eligible(&[
            PaseoNoticeSetting::TerminalInput,
            PaseoNoticeSetting::TerminalFinished,
        ]),
        plugins: if matches!(topics, NoticeTopics::CoreAndPlugins) {
            eligible(&[PaseoNoticeSetting::Plugins])
        } else {
            Delivery::Passive
        },
    }
}

pub(super) fn render(
    page: &Page,
    words: &'static Translator,
    tokens: &Tokens,
    cx: &mut Context<'_, Page>,
) -> Option<Div> {
    let prefs = desktop::preferences(cx)?.clone();
    let text = words.notifications();
    let capable = desktop::ready(cx);
    let enabled = prefs.enabled(&PaseoNoticeSetting::System);
    let mut card = settings::card(tokens).child(toggle(
        "paseo-notice-enabled".into(),
        text.delivery(),
        PaseoNoticeSetting::System,
        prefs.enabled(&PaseoNoticeSetting::System),
        capable,
        true,
        tokens,
        cx,
    ));
    if !capable {
        card = card.child(settings::row(
            text.delivery_none(),
            None,
            None,
            false,
            tokens,
        ));
        return Some(settings::section(text.system(), card, tokens));
    }
    let labels = words.paseo_notices();
    let controls = [
        (
            "paseo-agent-permission",
            labels.agent_permission(),
            PaseoNoticeSetting::AgentPermission,
        ),
        (
            "paseo-agent-error",
            labels.agent_error(),
            PaseoNoticeSetting::AgentError,
        ),
        (
            "paseo-agent-finished",
            text.session_finished(),
            PaseoNoticeSetting::AgentFinished,
        ),
        (
            "paseo-terminal-input",
            text.terminal_needs_input(),
            PaseoNoticeSetting::TerminalInput,
        ),
        (
            "paseo-terminal-finished",
            text.terminal_finished(),
            PaseoNoticeSetting::TerminalFinished,
        ),
        (
            "paseo-notice-plugins",
            labels.plugin_alert(),
            PaseoNoticeSetting::Plugins,
        ),
    ];
    for (id, label, setting) in controls {
        card = card.child(toggle(
            id.into(),
            label,
            setting.clone(),
            prefs.enabled(&setting),
            enabled,
            false,
            tokens,
            cx,
        ));
    }
    card = sound(card, words, tokens, cx);
    let plugins = enabled && prefs.enabled(&PaseoNoticeSetting::Plugins);
    for plugin in page.plugins() {
        card = card.child(plugin_toggle(plugin, plugins, tokens, cx));
    }
    let test_button = outline_button("paseo-notice-test", text.test_send(), enabled, tokens);
    let test_button = if enabled {
        test_button.on_click(cx.listener(move |_, _, _, cx| {
            desktop::test(cx, text.test_title(), text.test_body());
        }))
    } else {
        test_button
    };
    Some(settings::section(
        text.system(),
        card.child(settings::row(
            text.test(),
            None,
            Some(test_button.into_any_element()),
            false,
            tokens,
        )),
        tokens,
    ))
}

fn sound(
    card: Div,
    words: &'static Translator,
    tokens: &Tokens,
    cx: &mut Context<'_, Page>,
) -> Div {
    let Some(prefs) = desktop::preferences(cx) else {
        return card;
    };
    if !desktop::sound_supported() {
        return card;
    }
    let setting = PaseoNoticeSetting::Sound;
    let on = prefs.enabled(&setting);
    let enabled = prefs.enabled(&PaseoNoticeSetting::System);
    card.child(toggle(
        "paseo-notice-sound".into(),
        words.paseo_notices().play_sound(),
        setting,
        on,
        enabled,
        false,
        tokens,
        cx,
    ))
}

fn plugin_toggle(
    plugin: &NoticePlugin,
    enabled: bool,
    tokens: &Tokens,
    cx: &mut Context<'_, Page>,
) -> Div {
    let setting = PaseoNoticeSetting::Plugin(plugin.clone());
    let on = desktop::preferences(cx).is_some_and(|prefs| prefs.enabled(&setting));
    toggle(
        format!("paseo-plugin-{}", plugin.as_str()).into(),
        plugin.as_str().to_owned(),
        setting,
        on,
        enabled,
        false,
        tokens,
        cx,
    )
}

#[expect(
    clippy::too_many_arguments,
    reason = "the shared settings switch and row carry explicit state and identity"
)]
fn toggle(
    id: SharedString,
    label: impl Into<SharedString>,
    setting: PaseoNoticeSetting,
    on: bool,
    enabled: bool,
    first: bool,
    tokens: &Tokens,
    cx: &mut Context<'_, Page>,
) -> Div {
    let control = settings::switch(id, on, enabled, false, 0, tokens);
    let control = if enabled {
        control.on_click(cx.listener(move |page, _, _, cx| {
            let Some(prefs) = desktop::preferences(cx) else {
                return;
            };
            let enabled = !prefs.enabled(&setting);
            local_preferences::request_change(
                PreferenceChange::PaseoNotice {
                    setting: setting.clone(),
                    enabled,
                },
                page.runtime(),
                cx,
            );
        }))
    } else {
        control
    };
    settings::row(label, None, Some(control.into_any_element()), first, tokens)
}
