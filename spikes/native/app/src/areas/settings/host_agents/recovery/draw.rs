//! Restart recovery's separate row and Cancel/Save sheet.

use vessel_app_kit::settings::{self, switch};
use vessel_app_kit::theme::spacing;
use vessel_app_kit::ui::{
    AnyElement, Context, Div, FluentBuilder as _, InteractiveElement as _, IntoElement as _,
    ParentElement as _, StatefulInteractiveElement as _, Styled as _, Window, div, px,
};
use vessel_app_kit::{
    ButtonKind, ControlSizing, DialogContent, DialogSize, Tokens, button_with_kind_at,
};
use vessel_app_view::restart_recovery::Draft;

use super::{Shell, info};
use crate::areas::settings::host_agents::{Open, prompt};

pub(in crate::areas::settings::host_agents) fn card(
    shell: &Shell,
    open: &Open,
    tokens: &Tokens,
    compact: bool,
    cx: &mut Context<'_, Shell>,
) -> Option<Div> {
    let policy = open.recovery.policy()?;
    let words = shell.words.restart_recovery();
    let control = controls(open, policy.enabled, shell, tokens, compact, cx);
    let state = &shell.areas.settings.host_agents.recovery;
    let error = state
        .edit
        .is_none()
        .then(|| open.recovery.refused())
        .flatten();
    Some(settings::card(tokens).child(settings::row_titled(
        info::title(shell, open, tokens, compact, cx),
        Some(words.hint().into()),
        error.map(|why| refusal(shell, why).into()),
        Some(control.into_any_element()),
        true,
        compact,
        tokens,
    )))
}

fn controls(
    open: &Open,
    on: bool,
    shell: &Shell,
    tokens: &Tokens,
    compact: bool,
    cx: &mut Context<'_, Shell>,
) -> Div {
    let words = shell.words.restart_recovery();
    let enabled = !open.recovery.saving();
    let edit = button_with_kind_at(
        "restart-recovery-edit",
        words.edit(),
        ButtonKind::Outline,
        prompt::enabled(on && enabled),
        ControlSizing::from_compact(compact),
        tokens,
    )
    .debug_selector(|| "restart-recovery-edit".to_owned())
    .role(gpui::Role::Button)
    .aria_label(words.edit_accessible())
    .when(on && enabled, |button| {
        let context = open.context.clone();
        button
            .focusable()
            .tab_stop(true)
            .on_click(cx.listener(move |shell, _, window, cx| {
                shell.recovery_edit(&context, window, cx);
            }))
    });
    let control = switch(
        "restart-recovery-switch",
        on,
        enabled,
        compact,
        open.recovery_turns,
        tokens,
    )
    .debug_selector(|| "restart-recovery-switch".to_owned())
    .focusable()
    .tab_stop(true)
    .role(gpui::Role::Switch)
    .aria_label(words.title())
    .aria_toggled(if on {
        gpui::Toggled::True
    } else {
        gpui::Toggled::False
    })
    .when(enabled, |control| {
        let context = open.context.clone();
        control.on_click(cx.listener(move |shell, _, _, cx| shell.recovery_toggle(&context, cx)))
    });
    div()
        .flex()
        .items_center()
        .gap(px(spacing::S3))
        .child(edit)
        .child(control)
}

pub(in crate::areas::settings::host_agents) fn dialog(
    shell: &Shell,
    tokens: &Tokens,
    window: &Window,
    cx: &mut Context<'_, Shell>,
) -> Option<AnyElement> {
    let state = &shell.areas.settings.host_agents;
    let open = state.open.as_ref()?;
    let Some(edit) = &state.recovery.edit else {
        return info::popover(shell, tokens, window, cx);
    };
    let words = shell.words.restart_recovery();
    let compact = vessel_app_kit::breakpoint::phone(window);
    let invalid = matches!(edit.draft, Draft::Invalid);
    let body = div()
        .flex()
        .flex_col()
        .gap(px(spacing::S2))
        .child(edit.field.element(tokens, compact, cx))
        .children(
            invalid.then(|| prompt::feedback(shell.words.host_agents().prompt_invalid(), tokens)),
        )
        .children(
            open.recovery
                .refused()
                .map(|problem| prompt::feedback(refusal(shell, problem), tokens)),
        );
    let source = edit.field.id();
    Some(vessel_app_kit::dialog(
        &state.recovery.dialog,
        DialogContent {
            title: words.prompt().into(),
            body: body.into_any_element(),
            footer: actions(edit, open, shell, tokens, compact, cx),
            size: DialogSize::Normal,
        },
        tokens,
        window,
        compact,
        move |shell, window, cx| shell.recovery_close(source, window, cx),
        cx,
    ))
}

fn actions(
    edit: &super::Edit,
    open: &Open,
    shell: &Shell,
    tokens: &Tokens,
    compact: bool,
    cx: &mut Context<'_, Shell>,
) -> Vec<AnyElement> {
    let words = shell.words.restart_recovery();
    let form_words = shell.words.host_agents();
    let source = edit.field.id();
    let saving = open.recovery.saving();
    let can_save = edit.draft.changed() && !saving;
    let sizing = ControlSizing::from_compact(compact);
    let cancel = button_with_kind_at(
        "restart-recovery-cancel",
        words.cancel(),
        ButtonKind::Ghost,
        prompt::enabled(!saving),
        sizing,
        tokens,
    )
    .debug_selector(|| "restart-recovery-cancel".to_owned())
    .role(gpui::Role::Button)
    .aria_label(words.cancel())
    .when(!saving, |button| {
        button
            .focusable()
            .tab_stop(true)
            .on_click(cx.listener(move |shell, _, window, cx| {
                shell.recovery_close(source, window, cx);
            }))
    });
    let save_label = if saving {
        form_words.prompt_saving()
    } else {
        form_words.prompt_save()
    };
    let save = button_with_kind_at(
        "restart-recovery-save",
        save_label,
        ButtonKind::Primary,
        prompt::enabled(can_save),
        sizing,
        tokens,
    )
    .debug_selector(|| "restart-recovery-save".to_owned())
    .role(gpui::Role::Button)
    .aria_label(save_label)
    .when(can_save, |button| {
        button
            .focusable()
            .tab_stop(true)
            .on_click(cx.listener(move |shell, _, window, cx| {
                shell.recovery_save(source, window, cx);
            }))
    });
    vec![cancel.into_any_element(), save.into_any_element()]
}

fn refusal(shell: &Shell, problem: vessel_app_view::idle_release::Problem) -> &'static str {
    if prompt::forbidden(problem) {
        shell.words.host_agents().forbidden()
    } else {
        shell.words.restart_recovery().refused()
    }
}
