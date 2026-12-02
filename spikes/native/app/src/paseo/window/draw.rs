//! Draw the app chrome, active host identity, and retained domain view using
//! the existing desktop theme and window controls.

use gpui::{Context, Div, IntoElement, Window, div, prelude::*, px};
use vessel_app_kit::{
    Tokens, Type, TypeExt as _, chrome, mark_mono, outline_button,
    theme::{radius, spacing},
    tokens,
};

use super::{Connection, Desktop, Route};
use crate::paseo::{TITLE, settings::local_preferences};

pub(super) fn desktop(
    desktop: &Desktop,
    window: &mut Window,
    cx: &mut Context<'_, Desktop>,
) -> Div {
    let tokens = tokens(cx);
    let title = div()
        .flex()
        .items_center()
        .gap(px(spacing::S2))
        .child(mark_mono(spacing::S3_5, tokens.text_primary))
        .child(div().type_(Type::Label).child(TITLE));
    let chrome = chrome::title_bar(title.into_any_element(), None, &tokens, window);
    div()
        .size_full()
        .flex()
        .flex_col()
        .bg(tokens.bg_shell)
        .text_color(tokens.text_primary)
        .child(chrome)
        .on_key_up(cx.listener(|this, _, _, _| this.keyboard.release()))
        .child(super::keyboard::toolbar(desktop.route, &tokens, cx))
        .child(connection(desktop, &tokens, cx))
        .child(navigation(desktop.route, &tokens, cx))
        .children(desktop.workspace_tabs().cloned())
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_h_0()
                .min_w_0()
                .bg(tokens.bg_base)
                .children(desktop.page()),
        )
        .children(super::keyboard::overlay(desktop, window, &tokens, cx))
}

fn connection(desktop: &Desktop, tokens: &Tokens, cx: &mut Context<'_, Desktop>) -> Div {
    let scope = desktop.scope.as_ref();
    let (status, color, error) = match scope.map(|scope| &scope.connection) {
        None => (
            "Disconnected",
            tokens.danger,
            desktop.startup_error.map(str::to_owned),
        ),
        Some(Connection::Connecting) if scope.is_some_and(|scope| scope.server.is_some()) => {
            ("Reconnecting", tokens.text_secondary, None)
        }
        Some(Connection::Connecting) => ("Connecting", tokens.text_secondary, None),
        Some(Connection::Connected) => ("Connected", tokens.st_ready, None),
        Some(Connection::Reconnecting(error)) => {
            ("Reconnecting", tokens.danger, Some(error.to_string()))
        }
    };
    let server = scope.and_then(|scope| scope.server.as_deref());
    let mut row = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(spacing::S2))
        .px(px(spacing::S4))
        .py(px(spacing::S2))
        .border_b_1()
        .border_color(tokens.border_faint)
        .child(
            div()
                .id("paseo-connection-status")
                .debug_selector(|| "paseo-connection-status".to_owned())
                .type_(Type::Label)
                .text_color(color)
                .child(status),
        );
    if let Some(server) = server {
        let host = format!("{} · {}", server.hostname, server.server_id);
        row = row.child(
            div()
                .id("paseo-connected-host")
                .debug_selector(|| "paseo-connected-host".to_owned())
                .type_(Type::Meta)
                .child(host),
        );
    }
    if let Some(error) = desktop.switch_error.as_deref().or(error.as_deref()) {
        row = row.child(
            div()
                .type_(Type::Meta)
                .text_color(tokens.danger)
                .child(error.to_owned()),
        );
    }
    row.children(start_control(desktop, tokens, cx))
}

fn start_control(desktop: &Desktop, tokens: &Tokens, cx: &mut Context<'_, Desktop>) -> Option<Div> {
    if !desktop.can_start() {
        return None;
    }
    let pending = desktop.start.pending();
    let label = if pending {
        "Starting Vessel 1 daemon…"
    } else {
        "Start Vessel 1 daemon"
    };
    let button = outline_button("paseo-start-daemon", label, !pending, tokens)
        .debug_selector(|| "paseo-start-daemon".to_owned())
        .when(!pending, |button| {
            button.on_click(cx.listener(|desktop, _, _, cx| desktop.start_daemon(cx)))
        });
    Some(
        div()
            .flex()
            .items_center()
            .gap(px(spacing::S2))
            .child(button)
            .children(
                desktop
                    .start
                    .feedback()
                    .map(|feedback| div().type_(Type::Meta).child(feedback.to_owned())),
            ),
    )
}

fn navigation(route: Route, tokens: &Tokens, cx: &mut Context<'_, Desktop>) -> Div {
    let words = local_preferences::words(cx);
    div()
        .flex()
        .flex_wrap()
        .gap(px(spacing::S1))
        .px(px(spacing::S3))
        .py(px(spacing::S2))
        .border_b_1()
        .border_color(tokens.border_faint)
        .children(Route::ALL.into_iter().map(|entry| {
            let id = entry.label();
            let label = entry.title(words);
            let color = if route == entry {
                tokens.text_primary
            } else {
                tokens.text_secondary
            };
            div()
                .id(id)
                .debug_selector(move || format!("paseo-route-{}", id.to_ascii_lowercase()))
                .role(gpui::Role::Button)
                .aria_label(label)
                .cursor_pointer()
                .rounded(px(radius::R2))
                .px(px(spacing::S2))
                .py(px(spacing::S1))
                .type_(Type::Label)
                .text_color(color)
                .when(route == entry, |row| row.bg(tokens.bg_active))
                .hover(|style| style.bg(tokens.bg_hover))
                .on_click(cx.listener(move |this, _, _, cx| this.show(entry, cx)))
                .child(label)
        }))
}
