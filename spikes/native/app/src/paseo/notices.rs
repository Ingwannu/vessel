//! The Paseo shell's Notifications and Usage pages share typography and
//! mount lifetime. Link owns wire messages, while each view owns its state.

mod attention;
mod delivery_settings;
mod desktop;
pub(super) use desktop::{install_desktop, viewing_agent};
mod usage;
mod usage_card;

use gpui::{AnyView, App, Window};
use vessel_app_kit::{
    Tokens, Type, TypeExt,
    theme::spacing,
    ui::{Div, ParentElement as _, Styled as _, div, px},
};
use vessel_app_view::localization::{LanguagePreference, Translator};

use super::PageContext;

/// Mount once per selected host so live events arrive with either page open.
pub(super) fn mount(page: &PageContext, window: &mut Window, cx: &mut App) -> AnyView {
    use gpui::AppContext as _;

    cx.new(|cx| attention::Page::new(page, window, cx)).into()
}

/// Retain the Usage view across reconnection and tab switches.
pub(super) fn mount_usage(page: &PageContext, _window: &mut Window, cx: &mut App) -> AnyView {
    use gpui::AppContext as _;

    cx.new(|cx| usage::Page::new(page, cx)).into()
}

fn words() -> Option<&'static Translator> {
    crate::language::Language::new()
        .prepare_saved(LanguagePreference::System)
        .ok()
}

fn body(title: &'static str, tokens: &Tokens) -> Div {
    div()
        .size_full()
        .min_h_0()
        .flex()
        .flex_col()
        .gap(px(spacing::S4))
        .p(px(spacing::S4))
        .type_(Type::Body)
        .bg(tokens.bg_base)
        .text_color(tokens.text_primary)
        .child(div().type_(Type::Title).child(title))
}
