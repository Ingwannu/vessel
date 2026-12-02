//! Prepared Board and Archive messages. The localized machine name and next
//! page caption stay independent of the saved scope and the typed search.

use vessel_app_kit::theme::spacing;
use vessel_app_kit::ui::{
    Context, Div, ParentElement as _, SharedString, StatefulInteractiveElement as _, Styled as _,
    Window, div, px,
};
use vessel_app_kit::{Tokens, Type, TypeExt as _, button};
use vessel_app_view::board::ARCHIVE_PAGE;
use vessel_app_view::localization::Number;

use crate::shell::Shell;

// Cap this paragraph so longer localized hints stay readable on wide boards.
const EMPTY_HINT_MAX_WIDTH: f32 = 360.0;

pub(crate) fn refresh_scope(shell: &mut Shell) {
    shell.areas.board.scoped_empty = shell
        .areas
        .board
        .scope
        .as_deref()
        .and_then(|machine| shell.words.board().empty_machine(machine).ok())
        .map(SharedString::from);
}

pub(crate) fn refresh_archive(shell: &mut Shell, window: &mut Window, cx: &mut Context<'_, Shell>) {
    let words = shell.words.board();
    let area = &mut shell.areas.board;
    area.query
        .set_placeholder(words.archive_search(), window, cx);
    // The next page is at most 30 records. Prepare its captions only on
    // entry and language changes, so no list draw needs Fluent formatting.
    area.archive_more = (1..=ARCHIVE_PAGE)
        .map(|count| {
            let count = u32::try_from(count).unwrap_or(u32::MAX);
            words.archive_more(Number::count(count)).map_or_else(
                |_| SharedString::from(count.to_string()),
                SharedString::from,
            )
        })
        .collect();
}

pub(crate) fn archive_more(shell: &Shell, count: usize) -> SharedString {
    shell
        .areas
        .board
        .archive_more
        .get(count.saturating_sub(1))
        .cloned()
        .unwrap_or_else(|| SharedString::from(count.to_string()))
}

/// The empty board: what to do, and a button that does it.
pub(super) fn empty(
    shell: &Shell,
    scope: Option<&str>,
    tokens: &Tokens,
    cx: &mut Context<'_, Shell>,
) -> Div {
    let words = shell.words.board();
    let neutral = tokens.neutral;
    let title = scope
        .and(shell.areas.board.scoped_empty.as_ref())
        .cloned()
        .unwrap_or_else(|| SharedString::new_static(words.empty()));
    div()
        .flex_1()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(spacing::S2))
        .p(px(spacing::S6))
        .child(
            div()
                .type_(Type::Title)
                .text_color(neutral.foreground)
                .text_center()
                .child(title),
        )
        .child(
            div()
                .max_w(px(EMPTY_HINT_MAX_WIDTH))
                .type_(Type::Body)
                .text_color(neutral.foreground_muted)
                .text_center()
                .child(words.empty_start()),
        )
        .child(
            div().pt(px(spacing::S2)).child(
                button(
                    "board-new",
                    shell.words.shell_nav().new_session(),
                    true,
                    tokens,
                )
                .on_click(
                    cx.listener(|shell, _event, window, cx| shell.start_from_board(window, cx)),
                ),
            ),
        )
}
