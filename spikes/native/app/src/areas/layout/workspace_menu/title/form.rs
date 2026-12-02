//! Draw the workspace-name editor with the shared compact/desktop dialog kit.

use super::{Edit, Shell, is_current};
use vessel_app_kit::{
    ButtonKind, ButtonState, ControlSizing, DialogContent, DialogSize, Tokens, button_with_kind_at,
    dialog,
    theme::spacing::{S2, S3},
    ui::{
        AnyElement, Context, Div, IntoElement as _, ParentElement as _,
        StatefulInteractiveElement as _, Styled as _, Window, div, px,
    },
};
use vessel_app_view::session::check_title;

pub(in crate::areas::layout) fn overlay(
    shell: &Shell,
    tokens: &Tokens,
    window: &mut Window,
    cx: &mut Context<'_, Shell>,
) -> Option<AnyElement> {
    let state = &shell.areas.layout.workspace_menu.title;
    if state.closed.take() {
        state.dialog.dismissed(window, cx);
    }
    let edit = state.edit.as_ref()?;
    if !is_current(shell, &edit.target) {
        state.dialog.dismissed(window, cx);
        return None;
    }
    let words = shell.words.layout();
    let compact = vessel_app_kit::breakpoint::phone(window);
    let sizing = ControlSizing::from_compact(compact);
    let body = div()
        .flex()
        .flex_col()
        .gap(px(S3))
        .pb(px(S2))
        .child(edit.field.rename_element(tokens, cx))
        .children(edit.failed.then(|| {
            div()
                .text_color(tokens.neutral.destructive)
                .child(words.workspace_name_unconfirmed().to_owned())
        }));
    let controls = buttons(shell, edit, sizing, tokens, cx);
    Some(dialog(
        &state.dialog,
        DialogContent {
            title: words.rename_workspace().to_owned().into(),
            body: body.child(controls).into_any_element(),
            footer: Vec::new(),
            size: DialogSize::Normal,
        },
        tokens,
        window,
        compact,
        Shell::cancel_workspace_name,
        cx,
    ))
}

const fn enabled(available: bool) -> ButtonState {
    if available {
        ButtonState::Enabled
    } else {
        ButtonState::Disabled
    }
}

fn buttons(
    shell: &Shell,
    edit: &Edit,
    sizing: ControlSizing,
    tokens: &Tokens,
    cx: &mut Context<'_, Shell>,
) -> Div {
    let words = shell.words.layout();
    let held = edit.pending.is_some();
    let savable = !held
        && check_title(&edit.field.text(cx))
            .is_ok_and(|title| edit.current.as_ref() != Some(&title));
    let resettable = !held && edit.current.is_some();
    let save = button_with_kind_at(
        "workspace-name-save",
        if held {
            words.rename_saving()
        } else {
            words.rename_save()
        }
        .to_owned(),
        ButtonKind::Primary,
        enabled(savable),
        sizing,
        tokens,
    )
    .on_click(cx.listener(|shell, _event, _window, cx| shell.press_workspace_name_save(cx)));
    let reset = button_with_kind_at(
        "workspace-name-reset",
        words.reset_workspace_name().to_owned(),
        ButtonKind::Secondary,
        enabled(resettable),
        sizing,
        tokens,
    )
    .on_click(cx.listener(|shell, _event, _window, cx| shell.submit_workspace_name(None, cx)));
    #[cfg(test)]
    let (save, reset) = {
        use vessel_app_kit::ui::InteractiveElement as _;
        (
            save.debug_selector(|| "workspace-name-save".to_owned()),
            reset.debug_selector(|| "workspace-name-reset".to_owned()),
        )
    };
    div()
        .flex()
        .flex_wrap()
        .gap(px(S2))
        .child(
            button_with_kind_at(
                "workspace-name-cancel",
                words.cancel().to_owned(),
                ButtonKind::Secondary,
                enabled(!held),
                sizing,
                tokens,
            )
            .on_click(
                cx.listener(|shell, _event, window, cx| shell.cancel_workspace_name(window, cx)),
            ),
        )
        .child(reset)
        .child(save)
}
