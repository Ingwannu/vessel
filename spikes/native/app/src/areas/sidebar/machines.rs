//! The sidebar grouped by machine (the Display menu's "Machine"; the
//! default until TRACKER 682): each machine of the book with its state, then its first
//! listed sessions (`Fleet::sidebar_machines`: ended ones only when asked
//! for, pinned first, in the chosen order), then "N more", which opens the
//! board on that machine (the page's `sidebar-machines.tsx`).
//!
//! [Decision Log]
//! - Purpose: a stopped node showed the transport's English text and the
//!   endpoint under the machine's name on a Korean screen (track G2's
//!   find, 2026-11-13).
//! - Choice: the reason is typed (`Reach::Unreachable`), so the row says
//!   it in the app's words in both languages (the state beside the name,
//!   one line of what to do under it); the transport's text is only the
//!   tooltip on that line, for whoever needs the detail.
//! - Trade-off: on touch (no tooltips) the transport's text is not on
//!   screen at all; the line says what to check, which is what a phone's
//!   owner can act on.

use vessel_app_kit::theme::spacing;
use vessel_app_kit::ui::{
    AnyElement, Context, Div, ElementId, InteractiveElement as _, IntoElement as _,
    ParentElement as _, StatefulInteractiveElement as _, Styled as _, div, px,
};
use vessel_app_kit::{Tokens, Type, TypeExt as _, dot, kicker};
use vessel_app_view::Reach;
use vessel_app_view::prefs::SidebarView;
use vessel_app_view::sidebar::SidebarMachine;

use super::layout::EndTarget;
use super::session_row::RowExtras;
use super::{INSET, Numbers, more_row};
use crate::routes::Route;
use crate::shell::Shell;

/// Every machine's group, in the book's order.
pub(super) fn groups(
    view: SidebarView,
    numbers: &Numbers,
    shell: &Shell,
    tokens: &Tokens,
    touch: bool,
    cx: &mut Context<'_, Shell>,
) -> Div {
    let mut list = div().flex().flex_col().gap(px(spacing::S3_5));
    let machines = shell
        .fleet
        .sidebar_machines(view, vessel_app_view::sidebar::SIDEBAR_SESSIONS);
    let final_machine = machines.len().checked_sub(1);
    for (index, machine) in machines.iter().enumerate() {
        list = list.child(group(
            machine,
            EndTarget::at(index, final_machine),
            numbers,
            shell,
            tokens,
            touch,
            cx,
        ));
    }
    list
}

/// A machine's name, its state, and its listed sessions (grouped by
/// project too, for its sessions in no listed project).
pub(super) fn group(
    listed: &SidebarMachine<'_>,
    end: EndTarget,
    numbers: &Numbers,
    shell: &Shell,
    tokens: &Tokens,
    touch: bool,
    cx: &mut Context<'_, Shell>,
) -> AnyElement {
    let mut rows = header(listed, shell, tokens, touch);
    let machine = listed.machine;
    let final_session = listed.sessions.len().checked_sub(1);
    for (index, card) in listed.sessions.iter().enumerate() {
        let extras = RowExtras {
            machine: None,
            number: numbers.of(card),
        };
        let row = super::session_row::session_row(card, extras, shell, tokens, touch, cx);
        let target = if listed.more == 0 {
            end.and(EndTarget::at(index, final_session))
        } else {
            EndTarget::Earlier
        };
        rows = rows.child(target.wrap(row, &shell.areas.sidebar.layout));
    }
    if listed.more > 0 {
        let name = machine.name.clone();
        rows = rows.child(
            end.wrap(
                more_row(
                    ElementId::Name(format!("more-{}", machine.name).into()),
                    listed.more,
                    shell,
                    tokens,
                )
                .on_click(cx.listener(move |this, _event, window, cx| {
                    this.scope_board(Some(name.clone()), cx);
                    this.go(Route::Board, window, cx);
                })),
                &shell.areas.sidebar.layout,
            ),
        );
    }
    if listed.sessions.is_empty() {
        return end.wrap(rows, &shell.areas.sidebar.layout);
    }
    rows.into_any_element()
}

/// Keeps the existing state/tooltip renderer independent of list reach.
fn header(listed: &SidebarMachine<'_>, shell: &Shell, tokens: &Tokens, touch: bool) -> Div {
    let words = shell.words.shell_nav();
    let machine = listed.machine;
    let (state, color) = match &machine.reach {
        Reach::Online => (words.online(), tokens.st_ready),
        Reach::Unreachable(_) => (words.unreachable(), tokens.danger),
    };
    let mut rows = div().flex().flex_col().gap(px(spacing::S0_5)).child(
        div()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(spacing::S1_5))
            .px(px(INSET))
            .pb(px(spacing::S0_5))
            .child(kicker(machine.name.clone(), tokens))
            .child(dot(color))
            .child(
                div()
                    .type_(Type::Tiny)
                    .text_color(tokens.text_tertiary)
                    .child(state),
            ),
    );
    if let Reach::Unreachable(why) = &machine.reach {
        let state = &shell.areas.sidebar;
        let line = div()
            .id(ElementId::Name(
                format!("unreachable-{}", machine.name).into(),
            ))
            .px(px(INSET))
            .type_(Type::Tiny)
            .text_color(tokens.text_tertiary)
            .child(words.unreachable_hint());
        rows = rows.child(
            state
                .tips
                .on(line, &state.place(&machine.name), why.clone(), touch),
        );
    }
    rows
}
