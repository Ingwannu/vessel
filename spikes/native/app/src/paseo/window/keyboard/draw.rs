//! Command-frame views share the native search field, list rows, modal
//! keyboard ownership, spacing, and accessibility affordances.

use gpui::{AnyElement, Context, Div, ElementId, SharedString, Window, div, prelude::*, px};
use vessel_app_kit::{
    ButtonKind, ButtonState, Tokens, Type, TypeExt as _, breakpoint, button_with_kind,
    command::{
        CommandFrame, CommandRow, command_empty, command_frame, command_heading, command_row,
    },
    settings,
    theme::spacing,
};
use vessel_app_view::{
    prefs::ActionId,
    shortcuts::{
        Action, definitions::Definition, rebinding::Edit, sequence_capture::CaptureVerdict,
    },
};

use super::{Desktop, Overlay, Route, capture};

pub(in crate::paseo::window) fn toolbar(
    route: Route,
    tokens: &Tokens,
    cx: &mut Context<'_, Desktop>,
) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(spacing::S2))
        .px(px(spacing::S3))
        .children((route == Route::Settings).then(|| {
            toolbar_action(
                "shortcut-settings",
                "Keyboard Shortcuts",
                Overlay::Edit,
                tokens,
                cx,
            )
        }))
        .child(toolbar_action(
            "command-center-button",
            "Command Center",
            Overlay::Palette,
            tokens,
            cx,
        ))
}

fn toolbar_action(
    id: &'static str,
    text: &'static str,
    overlay: Overlay,
    tokens: &Tokens,
    cx: &mut Context<'_, Desktop>,
) -> AnyElement {
    button_with_kind(id, text, ButtonKind::Ghost, ButtonState::Enabled, tokens)
        .focusable()
        .tab_stop(true)
        .on_click(cx.listener(move |this, _, window, cx| this.toggle_overlay(overlay, window, cx)))
        .into_any_element()
}

pub(in crate::paseo::window) fn overlay(
    desktop: &Desktop,
    window: &Window,
    tokens: &Tokens,
    cx: &mut Context<'_, Desktop>,
) -> Option<AnyElement> {
    let mode = desktop.keyboard.overlay?;
    let search = desktop.keyboard.search.as_ref()?;
    let compact = breakpoint::phone(window);
    let rows = if mode == Overlay::Palette {
        command_results(desktop, compact, tokens, cx)
    } else {
        vec![shortcut_results(desktop, mode, tokens, cx).into_any_element()]
    };
    let list = div()
        .id("paseo-keyboard-results")
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .track_scroll(&desktop.keyboard.scroll)
        .children(rows)
        .into_any_element();
    Some(command_frame(
        CommandFrame {
            search: search.element(tokens, compact, cx),
            list,
            compact,
        },
        Desktop::keyboard_overlay_key,
        Desktop::close_keyboard,
        tokens,
        window,
        cx,
    ))
}

fn command_results(
    desktop: &Desktop,
    compact: bool,
    tokens: &Tokens,
    cx: &mut Context<'_, Desktop>,
) -> Vec<AnyElement> {
    let rows = desktop.palette_rows(cx);
    if rows.is_empty() {
        return vec![
            command_empty("No matching commands or workspaces.", tokens).into_any_element(),
        ];
    }
    let active = desktop.keyboard.cursor.min(rows.len().saturating_sub(1));
    rows.into_iter()
        .enumerate()
        .map(|(index, row)| {
            command_row(
                ElementId::Name(format!("paseo-command-{index}").into()),
                CommandRow {
                    title: row.title.into(),
                    subtitle: row.detail.map(Into::into),
                    active: index == active,
                    ..CommandRow::default()
                },
                compact,
                tokens,
            )
            .on_click(cx.listener(move |this, _, window, cx| {
                this.choose_command(&row.target, window, cx);
            }))
            .into_any_element()
        })
        .collect()
}

fn shortcut_results(
    desktop: &Desktop,
    mode: Overlay,
    tokens: &Tokens,
    cx: &mut Context<'_, Desktop>,
) -> Div {
    let mut card = settings::card(tokens);
    let query = desktop.keyboard.query.trim().to_lowercase();
    let mut first = true;
    for row in capture::rows() {
        if capture::label(row.action, cx)
            .to_lowercase()
            .contains(&query)
        {
            card = card.child(shortcut_row(
                desktop,
                row,
                first,
                mode == Overlay::Edit,
                tokens,
                cx,
            ));
            first = false;
        }
    }
    div()
        .p(px(spacing::S3))
        .child(command_heading("Keyboard Shortcuts", true, tokens))
        .children(desktop.keyboard.notice.map(|text| message(text, tokens)))
        .child(card)
}

fn shortcut_row(
    desktop: &Desktop,
    row: &Definition<Action>,
    first: bool,
    editable: bool,
    tokens: &Tokens,
    cx: &mut Context<'_, Desktop>,
) -> Div {
    let keys = desktop
        .keyboard
        .bindings
        .iter()
        .filter(|binding| binding.id == row.id)
        .map(|binding| {
            binding
                .keys
                .chords()
                .map(capture::chord_label)
                .collect::<Vec<_>>()
                .join(" then ")
        })
        .collect::<Vec<_>>();
    let bound = !keys.is_empty();
    let hint = if bound {
        keys.join(" / ")
    } else {
        "Not set".to_owned()
    };
    let row_text = capture::label(row.action, cx).to_owned();
    let changed = super::local_preferences::preferences(cx)
        .is_some_and(|prefs| prefs.shortcuts.contains_key(&row.id));
    let control =
        editable.then(|| edit_actions(&row.id, bound, changed, tokens, cx).into_any_element());
    let line = settings::row(row_text, Some(hint.into()), control, first, tokens);
    let captured = desktop
        .keyboard
        .capture
        .as_ref()
        .filter(|capture| capture.binding == row.id);
    div().child(line).children(captured.map(|capture| {
        let text = capture
            .chords()
            .map(capture::chord_label)
            .collect::<Vec<_>>()
            .join(" then ");
        let verdict = desktop.capture_verdict(capture);
        recording(text, &verdict, tokens, cx)
    }))
}

fn edit_actions(
    id: &ActionId,
    bound: bool,
    changed: bool,
    tokens: &Tokens,
    cx: &mut Context<'_, Desktop>,
) -> Div {
    let bind = id.clone();
    let clear = id.clone();
    let reset = id.clone();
    let controls = div().flex().flex_wrap().gap(px(spacing::S2)).child(
        edit_button(
            action_id(id, "bind"),
            if bound { "Rebind" } else { "Bind" },
            true,
            tokens,
        )
        .on_click(cx.listener(move |this, _, window, cx| this.begin_capture(&bind, window, cx))),
    );
    controls
        .children(bound.then(|| {
            edit_button(action_id(id, "clear"), "Unassign", true, tokens).on_click(
                cx.listener(move |this, _, _, cx| this.edit_shortcut(&clear, Edit::Clear, cx)),
            )
        }))
        .children(changed.then(|| {
            edit_button(action_id(id, "reset"), "Reset", true, tokens).on_click(
                cx.listener(move |this, _, _, cx| this.edit_shortcut(&reset, Edit::Reset, cx)),
            )
        }))
}

fn recording(
    text: String,
    verdict: &CaptureVerdict,
    tokens: &Tokens,
    cx: &mut Context<'_, Desktop>,
) -> Div {
    let (ready, hint) = match verdict {
        CaptureVerdict::Waiting => (false, "Press the shortcut to record it."),
        CaptureVerdict::IndexRequired => (false, "End with a number from 1 to 9."),
        CaptureVerdict::Refused(_) => (false, "That keystroke is unavailable."),
        CaptureVerdict::Ready { conflicts, .. } if !conflicts.is_empty() => {
            (false, "That shortcut is already assigned.")
        }
        CaptureVerdict::Ready { .. } => (true, "Press Backspace to remove the last step."),
    };
    let done = edit_button("shortcut-record-done", "Done", ready, tokens).when(ready, |button| {
        button.on_click(cx.listener(|this, _, _, cx| this.accept_capture(cx)))
    });
    let cancel = edit_button("shortcut-record-cancel", "Cancel", true, tokens)
        .on_click(cx.listener(|this, _, _, cx| this.cancel_capture(cx)));
    div()
        .flex()
        .flex_col()
        .gap(px(spacing::S2))
        .p(px(spacing::S3))
        .child(message(hint, tokens))
        .when(!text.is_empty(), |body| body.child(message(text, tokens)))
        .child(div().flex().gap(px(spacing::S2)).child(done).child(cancel))
}

fn edit_button(
    id: impl Into<ElementId>,
    text: &'static str,
    ready: bool,
    tokens: &Tokens,
) -> gpui::Stateful<Div> {
    button_with_kind(
        id,
        text,
        ButtonKind::Secondary,
        if ready {
            ButtonState::Enabled
        } else {
            ButtonState::Disabled
        },
        tokens,
    )
    .focusable()
    .tab_stop(ready)
}

fn action_id(id: &ActionId, action: &str) -> ElementId {
    ElementId::Name(format!("shortcut-{action}-{}", id.as_str()).into())
}

fn message(text: impl Into<SharedString>, tokens: &Tokens) -> Div {
    div()
        .type_(Type::Meta)
        .text_color(tokens.text_secondary)
        .child(text.into())
}
