//! Draw the app chrome, active host identity, and retained domain view using
//! the existing desktop theme and window controls.

use gpui::{Context, Div, IntoElement, Window, div, prelude::*, px};
use vessel_app_kit::{
    Tokens, Type, TypeExt as _, chrome, mark_mono,
    theme::{radius, spacing},
    tokens,
};

use super::{Connection, Desktop, Route};
use crate::paseo::TITLE;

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
        .child(connection(desktop, &tokens))
        .child(navigation(desktop.route, &tokens, cx))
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
}

fn connection(desktop: &Desktop, tokens: &Tokens) -> Div {
    let scope = desktop.scope.as_ref();
    let (status, color, error) = match scope.map(|scope| &scope.connection) {
        None => ("Disconnected", tokens.danger, desktop.startup_error),
        Some(Connection::Connecting) => ("Connecting", tokens.text_secondary, None),
        Some(Connection::Connected) => ("Connected", tokens.st_ready, None),
        Some(Connection::Reconnecting(error)) => {
            ("Reconnecting", tokens.danger, Some(error.as_str()))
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
    if let Some(error) = desktop.switch_error.as_deref().or(error) {
        row = row.child(
            div()
                .type_(Type::Meta)
                .text_color(tokens.danger)
                .child(error.to_owned()),
        );
    }
    row
}

fn navigation(route: Route, tokens: &Tokens, cx: &mut Context<'_, Desktop>) -> Div {
    div()
        .flex()
        .flex_wrap()
        .gap(px(spacing::S1))
        .px(px(spacing::S3))
        .py(px(spacing::S2))
        .border_b_1()
        .border_color(tokens.border_faint)
        .children(Route::ALL.into_iter().map(|entry| {
            let label = entry.label();
            let color = if route == entry {
                tokens.text_primary
            } else {
                tokens.text_secondary
            };
            div()
                .id(format!("paseo-route-{label}"))
                .debug_selector(move || format!("paseo-route-{}", label.to_ascii_lowercase()))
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
