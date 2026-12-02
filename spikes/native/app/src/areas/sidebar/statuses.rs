//! The sidebar grouped by status (the Display menu's "Status"; Paseo's
//! five status buckets), each session naming its machine,
//! each group's "N more" opening the board (the page's
//! `sidebar-statuses.tsx`, `Fleet::sidebar_statuses`).

use vessel_app_kit::theme::spacing;
use vessel_app_kit::ui::{
    Context, Div, ElementId, FluentBuilder as _, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, div, px,
};
use vessel_app_kit::{Tokens, Type, TypeExt as _, kicker};
use vessel_app_view::prefs::SidebarView;
use vessel_app_view::sidebar::{SIDEBAR_STATUS_SESSIONS, SidebarStatus};

use super::layout::EndTarget;
use super::session_row::RowExtras;
use super::{INSET, Numbers, more_row};
use crate::routes::Route;
use crate::shell::Shell;

/// Every status group with sessions, in the marks' order; "No sessions"
/// when there are none.
pub(super) fn groups(
    view: SidebarView,
    numbers: &Numbers,
    shell: &Shell,
    tokens: &Tokens,
    touch: bool,
    cx: &mut Context<'_, Shell>,
) -> Div {
    let words = shell.words.sidebar();
    let groups = shell.fleet.sidebar_statuses(view, SIDEBAR_STATUS_SESSIONS);
    let mut list = div().flex().flex_col().gap(px(spacing::S3_5));
    if groups.is_empty() && shell.loaded {
        list = list.child(
            div()
                .px(px(INSET))
                .type_(Type::Meta)
                .text_color(tokens.text_tertiary)
                .map(|note| shell.reading_direction().align(note))
                .child(words.status_empty()),
        );
    }
    let final_group = groups.len().checked_sub(1);
    for (group_index, group) in groups.iter().enumerate() {
        let end = EndTarget::at(group_index, final_group);
        list = list.child(status_group(group, end, numbers, shell, tokens, touch, cx));
    }
    list
}

/// Retains one status renderer while the final existing row gains reveal.
fn status_group(
    group: &SidebarStatus<'_>,
    end: EndTarget,
    numbers: &Numbers,
    shell: &Shell,
    tokens: &Tokens,
    touch: bool,
    cx: &mut Context<'_, Shell>,
) -> Div {
    let words = shell.words.sidebar();
    let mut rows = div().flex().flex_col().gap(px(spacing::S0_5)).child(
        div().px(px(INSET)).pb(px(spacing::S0_5)).child(
            shell
                .reading_direction()
                .align(kicker(words.bucket(group.bucket), tokens)),
        ),
    );
    let last = group.sessions.len().checked_sub(1);
    for (index, card) in group.sessions.iter().enumerate() {
        let extras = RowExtras {
            machine: Some(card.machine.as_str()),
            number: numbers.of(card),
        };
        let row = super::session_row::session_row(card, extras, shell, tokens, touch, cx);
        let target = if group.more == 0 {
            end.and(EndTarget::at(index, last))
        } else {
            EndTarget::Earlier
        };
        rows = rows.child(target.wrap(row, &shell.areas.sidebar.layout));
    }
    if group.more > 0 {
        rows = rows.child(
            end.wrap(
                more_row(
                    ElementId::Name(format!("more-{:?}", group.bucket).into()),
                    group.more,
                    shell,
                    tokens,
                )
                .on_click(cx.listener(|this, _event, window, cx| {
                    this.scope_board(None, cx);
                    this.go(Route::Board, window, cx);
                })),
                &shell.areas.sidebar.layout,
            ),
        );
    }
    rows
}
