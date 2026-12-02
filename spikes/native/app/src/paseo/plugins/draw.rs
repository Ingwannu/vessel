//! Native plugin inventory and log views. Every daemon string is rendered
//! as plain text through GPUI. No markup renderer is used on this route.

use gpui::prelude::FluentBuilder as _;
use gpui::{
    Context, Div, InteractiveElement as _, IntoElement, ParentElement as _, Render, SharedString,
    StatefulInteractiveElement as _, Styled as _, Window, div, px,
};
use vessel_app_kit::theme::spacing::{S2, S3, S4};
use vessel_app_kit::{Tokens, Type, TypeExt as _, outline_button, settings, tokens};
use vessel_app_link::paseo::plugins::{ClientContribution, Inventory, LogEntry, LogStream, Plugin};
use vessel_app_view::{localization::Plugins as Words, plugins::status_word};

use super::{Connection, Details, Plugins, Read};

impl Render for Plugins {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let tokens = tokens(cx);
        let compact = vessel_app_kit::breakpoint::phone(window);
        let body = self.words.map(|translator| {
            let words = translator.plugins();
            match self.connection {
                Connection::Connecting => notice(words.loading(), &tokens),
                Connection::Offline => notice(words.offline_title(), &tokens),
                Connection::Online(_) => match self.details.as_ref() {
                    Some(details) => logs_view(details, words, &tokens, cx),
                    None => inventory_view(&self.inventory, words, &tokens, compact, cx),
                },
            }
        });
        div()
            .id(if self.details.is_some() {
                "paseo-plugin-logs"
            } else {
                "paseo-plugin-inventory"
            })
            .size_full()
            .min_h_0()
            .overflow_y_scroll()
            .p(px(S4))
            .children(body)
    }
}

fn inventory_view(
    inventory: &Read<Inventory>,
    words: Words<'_>,
    tokens: &Tokens,
    compact: bool,
    cx: &mut Context<'_, Plugins>,
) -> Div {
    let loading = matches!(inventory, Read::Loading);
    let refresh = outline_button(
        "paseo-plugins-refresh",
        words.logs_refresh().to_owned(),
        !loading,
        tokens,
    )
    .when(!loading, |button| {
        button.on_click(cx.listener(|page, _, _, cx| page.refresh(cx)))
    });
    let body = match inventory {
        Read::Loading => notice(words.loading(), tokens),
        Read::Failed => notice(words.error_title(), tokens),
        Read::Ready(inventory) => {
            let mut body = column();
            if inventory.installations_error.is_some() {
                body = body.child(notice(words.paseo_installations_failed(), tokens));
            }
            if inventory.catalog_error.is_some() {
                body = body.child(notice(words.paseo_catalog_failed(), tokens));
            }
            if inventory.plugins.is_empty()
                && inventory.installations_error.is_none()
                && inventory.catalog_error.is_none()
            {
                body = body.child(notice(words.paseo_empty(), tokens));
            }
            body.when(!inventory.plugins.is_empty(), |body| {
                body.child(
                    settings::card(tokens).children(inventory.plugins.iter().enumerate().map(
                        |(index, plugin)| row(plugin, words, index == 0, compact, tokens, cx),
                    )),
                )
            })
        }
    };
    column()
        .child(
            toolbar()
                .child(div().type_(Type::Title).child(words.title().to_owned()))
                .child(refresh),
        )
        .child(body)
}

fn row(
    plugin: &Plugin,
    words: Words<'_>,
    first: bool,
    compact: bool,
    tokens: &Tokens,
    cx: &mut Context<'_, Plugins>,
) -> Div {
    let plugin_id = plugin.id.clone();
    let action = outline_button(
        SharedString::from(format!("paseo-plugin-open-logs-{}", plugin.id.as_str())),
        words.logs().to_owned(),
        true,
        tokens,
    )
    .aria_label(log_title(&plugin_id, words))
    .on_click(cx.listener(move |page, _, _, cx| page.show_logs(plugin_id.clone(), cx)));
    let facts = [
        Some(status_word(words, plugin.status)),
        plugin.name.as_ref().map(|_| plugin.id.as_str()),
        plugin.description.as_deref(),
        plugin.contribution.map(|kind| match kind {
            ClientContribution::Published => words.paseo_client_bundle(),
            ClientContribution::DaemonOnly => words.paseo_daemon_only(),
            ClientContribution::Unspecified => words.paseo_catalog_entry(),
        }),
    ];
    let hint = facts.into_iter().flatten().collect::<Vec<_>>().join("\n");
    settings::row_at(
        plugin
            .name
            .clone()
            .unwrap_or_else(|| plugin.id.as_str().to_owned()),
        Some(hint.into()),
        plugin.failure.clone().map(Into::into),
        Some(action.into_any_element()),
        first,
        compact,
        tokens,
    )
}

fn logs_view(
    details: &Details,
    words: Words<'_>,
    tokens: &Tokens,
    cx: &mut Context<'_, Plugins>,
) -> Div {
    let plugin = details.plugin.clone();
    let title = log_title(&plugin, words);
    let loading = matches!(details.entries, Read::Loading);
    let back = outline_button(
        "paseo-plugin-back",
        words.paseo_back().to_owned(),
        true,
        tokens,
    )
    .on_click(cx.listener(|page, _, _, cx| {
        page.close_logs();
        cx.notify();
    }));
    let refresh = outline_button(
        "paseo-plugin-logs-refresh",
        words.logs_refresh().to_owned(),
        !loading,
        tokens,
    )
    .when(!loading, |button| {
        button.on_click(cx.listener(move |page, _, _, cx| page.show_logs(plugin.clone(), cx)))
    });
    let body = match &details.entries {
        Read::Loading => notice(words.logs_loading(), tokens),
        Read::Failed => notice(words.logs_error_title(), tokens),
        Read::Ready(entries) if entries.is_empty() => notice(words.logs_empty(), tokens),
        Read::Ready(entries) => settings::card(tokens)
            .children(entries.iter().map(|entry| log_line(entry, words, tokens))),
    };
    column()
        .child(toolbar().child(back).child(refresh))
        .child(div().type_(Type::Title).child(title))
        .child(body)
}

fn log_line(entry: &LogEntry, words: Words<'_>, tokens: &Tokens) -> Div {
    let (stream, tone) = match entry.stream {
        LogStream::Stdout => (words.paseo_stdout(), tokens.neutral.foreground),
        LogStream::Stderr => (words.paseo_stderr(), tokens.neutral.destructive),
    };
    div()
        .p(px(S2))
        .flex()
        .flex_col()
        .child(
            div()
                .type_(Type::Meta)
                .text_color(tokens.neutral.foreground_muted)
                .child(format!("{} · {stream}", entry.timestamp)),
        )
        .child(
            div()
                .type_(Type::Body)
                .text_color(tone)
                .child(entry.message.clone()),
        )
}

fn log_title(plugin: &super::PluginId, words: Words<'_>) -> String {
    words
        .logs_title(plugin.as_str())
        .unwrap_or_else(|_| plugin.as_str().to_owned())
}

fn toolbar() -> Div {
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(px(S2))
}

fn column() -> Div {
    div().flex().flex_col().gap(px(S3))
}

fn notice(text: &str, tokens: &Tokens) -> Div {
    div()
        .type_(Type::Body)
        .text_color(tokens.neutral.foreground_muted)
        .child(text.to_owned())
}
