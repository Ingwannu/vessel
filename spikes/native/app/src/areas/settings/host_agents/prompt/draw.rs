//! Draw only the prompt card and its adaptive kit dialog.

use vessel_app_kit::settings;
use vessel_app_kit::theme::spacing;
use vessel_app_kit::ui::{
    AnyElement, Context, Div, FluentBuilder as _, InteractiveElement as _, IntoElement as _,
    ParentElement as _, StatefulInteractiveElement as _, Styled as _, Window, div, px,
};
use vessel_app_kit::{
    ButtonKind, ButtonState, ControlSizing, DialogContent, DialogSize, Tokens, Type, TypeExt as _,
    button_with_kind_at,
};
use vessel_app_view::idle_release::Problem;
use vessel_proto::ErrorCode;

use super::{Edit, Editor, Shell};

pub(in crate::areas::settings) fn card(
    shell: &Shell,
    tokens: &Tokens,
    compact: bool,
    cx: &mut Context<'_, Shell>,
) -> Div {
    let words = shell.words.host_agents();
    let edit = button_with_kind_at(
        "host-system-prompt-edit",
        words.prompt_edit(),
        ButtonKind::Outline,
        ButtonState::Enabled,
        ControlSizing::from_compact(compact),
        tokens,
    )
    .debug_selector(|| "host-system-prompt-edit".to_owned())
    .focusable()
    .tab_stop(true)
    .role(gpui::Role::Button)
    .aria_label(words.prompt_edit())
    .on_click(cx.listener(|shell, _, window, cx| shell.host_prompt_open(window, cx)));
    settings::card(tokens).child(settings::row_at(
        words.prompt_title(),
        Some(words.prompt_hint().into()),
        None,
        Some(edit.into_any_element()),
        true,
        compact,
        tokens,
    ))
}

pub(in crate::areas::settings) fn dialog(
    shell: &Shell,
    tokens: &Tokens,
    window: &Window,
    cx: &mut Context<'_, Shell>,
) -> Option<AnyElement> {
    let state = &shell.areas.settings.host_agents;
    let words = shell.words.host_agents();
    let compact = vessel_app_kit::breakpoint::phone(window);
    let (body, footer) = match state.prompt.as_ref()? {
        Editor::Reading(_) | Editor::Loaded(_) => (
            div()
                .type_(Type::Body)
                .text_color(tokens.neutral.foreground_muted)
                .child(words.prompt_loading())
                .into_any_element(),
            Vec::new(),
        ),
        Editor::Failed(problem) => (
            feedback(
                if forbidden(*problem) {
                    words.forbidden()
                } else {
                    words.prompt_read_failed()
                },
                tokens,
            )
            .into_any_element(),
            Vec::new(),
        ),
        Editor::Editing(edit) => (
            editor(edit, shell, tokens, compact, cx),
            actions(edit, shell, tokens, compact, cx),
        ),
        Editor::Kept => return None,
    };
    Some(vessel_app_kit::dialog(
        &state.prompt_dialog,
        DialogContent {
            title: words.prompt_dialog().into(),
            body,
            footer,
            size: DialogSize::Normal,
        },
        tokens,
        window,
        compact,
        Shell::host_prompt_close,
        cx,
    ))
}

fn editor(
    edit: &Edit,
    shell: &Shell,
    tokens: &Tokens,
    compact: bool,
    cx: &mut Context<'_, Shell>,
) -> AnyElement {
    let words = shell.words.host_agents();
    let error = if edit.model.invalid() {
        Some(words.prompt_invalid())
    } else {
        edit.model.refused().map(|problem| {
            if forbidden(problem) {
                words.forbidden()
            } else {
                words.prompt_save_failed()
            }
        })
    };
    div()
        .flex()
        .flex_col()
        .gap(px(spacing::S2))
        .child(edit.field.element(tokens, compact, cx))
        .children(error.map(|error| feedback(error, tokens)))
        .into_any_element()
}

fn actions(
    edit: &Edit,
    shell: &Shell,
    tokens: &Tokens,
    compact: bool,
    cx: &mut Context<'_, Shell>,
) -> Vec<AnyElement> {
    let words = shell.words.host_agents();
    let sizing = ControlSizing::from_compact(compact);
    let reset = button_with_kind_at(
        "host-system-prompt-reset",
        words.prompt_reset(),
        ButtonKind::Ghost,
        enabled(edit.model.can_reset()),
        sizing,
        tokens,
    )
    .debug_selector(|| "host-system-prompt-reset".to_owned())
    .role(gpui::Role::Button)
    .aria_label(words.prompt_reset())
    .when(edit.model.can_reset(), |button| {
        button
            .focusable()
            .tab_stop(true)
            .on_click(cx.listener(|shell, _, window, cx| shell.host_prompt_reset(window, cx)))
    });
    let save = button_with_kind_at(
        "host-system-prompt-save",
        if edit.model.saving() {
            words.prompt_saving()
        } else {
            words.prompt_save()
        },
        ButtonKind::Primary,
        enabled(edit.model.can_save()),
        sizing,
        tokens,
    )
    .debug_selector(|| "host-system-prompt-save".to_owned())
    .role(gpui::Role::Button)
    .aria_label(if edit.model.saving() {
        words.prompt_saving()
    } else {
        words.prompt_save()
    })
    .when(edit.model.can_save(), |button| {
        button
            .focusable()
            .tab_stop(true)
            .on_click(cx.listener(|shell, _, window, cx| shell.host_prompt_save(window, cx)))
    });
    vec![reset.into_any_element(), save.into_any_element()]
}

pub(in crate::areas::settings::host_agents) const fn enabled(on: bool) -> ButtonState {
    if on {
        ButtonState::Enabled
    } else {
        ButtonState::Disabled
    }
}

pub(in crate::areas::settings::host_agents) fn feedback(
    text: &'static str,
    tokens: &Tokens,
) -> Div {
    div()
        .type_(Type::Meta)
        .text_color(tokens.neutral.destructive)
        .child(text)
}

pub(in crate::areas::settings::host_agents) const fn forbidden(problem: Problem) -> bool {
    matches!(
        problem,
        Problem::Refused(ErrorCode::Forbidden | ErrorCode::Unauthorized)
    )
}
