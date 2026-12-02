use vessel_app_kit::dialog::{DialogContent, DialogSize, dialog};
use vessel_app_kit::reading_direction::ReadingDirection;
use vessel_app_kit::theme::spacing::{S1, S2, S3};
use vessel_app_kit::ui::{
    AnyElement, Context, Div, FluentBuilder as _, InteractiveElement as _, IntoElement as _,
    ParentElement as _, StatefulInteractiveElement as _, Styled as _, Window, div, px,
};
use vessel_app_kit::{Tokens, Type, TypeExt as _, button, outline_button, settings};
use vessel_app_view::onboarding::{Open, Step};

use super::DESKTOP;
use crate::areas::{draft, settings::theme_card};
use crate::shell::Shell;

pub(crate) fn general_row(
    shell: &Shell,
    tokens: &Tokens,
    compact: bool,
    cx: &mut Context<'_, Shell>,
) -> Option<Div> {
    if !DESKTOP {
        return None;
    }
    let words = shell.words.general();
    let enabled = !shell.fleet.machines.is_empty();
    let control = outline_button("setup-reopen", words.setup_reopen(), enabled, tokens)
        .debug_selector(|| "setup-reopen".to_owned())
        .when(enabled, |button| {
            button.on_click(cx.listener(|shell, _event, window, cx| {
                shell.reopen_onboarding(window, cx);
            }))
        });
    Some(
        settings::row_at(
            words.setup_title(),
            Some(words.setup_hint().into()),
            None,
            Some(control.into_any_element()),
            false,
            compact,
            tokens,
        )
        .map(|row| settings::reading_row(row, shell.reading_direction())),
    )
}

pub(crate) fn resume_bar(
    shell: &Shell,
    tokens: &Tokens,
    cx: &mut Context<'_, Shell>,
) -> Option<Div> {
    shell.areas.onboarding.paused.then(|| {
        div().flex().justify_end().px(px(S3)).child(
            outline_button(
                "setup-resume",
                shell.words.general().setup_resume(),
                true,
                tokens,
            )
            .on_click(cx.listener(|shell, _event, window, cx| {
                let state = &mut shell.areas.onboarding;
                if state.paused {
                    state.paused = false;
                    state.dialog.focus(window, cx);
                    cx.notify();
                }
            })),
        )
    })
}

pub(crate) fn render(
    shell: &Shell,
    tokens: &Tokens,
    window: &Window,
    cx: &mut Context<'_, Shell>,
) -> Option<AnyElement> {
    let state = &shell.areas.onboarding;
    let open = state.open()?;
    let words = shell.words.general();
    let compact = draft::compact(window);
    let visit = open.visit;
    let mut steps = shell
        .reading_direction()
        .row(div().flex().flex_wrap().gap(px(S1)));
    for (index, &step) in Step::list(open.client).iter().enumerate() {
        steps = steps.child(
            button(
                ("setup-step", index),
                label(shell, step),
                step == open.step,
                tokens,
            )
            .on_click(cx.listener(move |shell, _event, _window, cx| {
                let state = &mut shell.areas.onboarding;
                if state.owns(visit) {
                    state.model.go_to(step);
                    cx.notify();
                }
            })),
        );
    }
    let body = div()
        .flex()
        .flex_col()
        .gap(px(S3))
        .child(steps)
        .child(step_body(open, shell, tokens, compact, cx))
        .into_any_element();
    let mut footer = Vec::new();
    let last = open.step.following(open.client).is_none();
    if !last {
        footer.push(
            button("setup-skip", words.setup_skip(), false, tokens)
                .debug_selector(|| "setup-skip".to_owned())
                .on_click(cx.listener(move |shell, _event, window, cx| {
                    shell.close_onboarding(visit, window, cx);
                }))
                .into_any_element(),
        );
    }
    if open.step.previous(open.client).is_some() {
        footer.push(
            button("setup-back", words.setup_back(), false, tokens)
                .on_click(cx.listener(move |shell, _event, _window, cx| {
                    let state = &mut shell.areas.onboarding;
                    if state.owns(visit) {
                        state.model.back();
                        cx.notify();
                    }
                }))
                .into_any_element(),
        );
    }
    let primary = if last {
        words.setup_finish()
    } else {
        words.setup_continue()
    };
    footer.push(
        button("setup-next", primary, true, tokens)
            .debug_selector(|| "setup-next".to_owned())
            .on_click(cx.listener(move |shell, _event, window, cx| {
                shell.advance_onboarding(visit, window, cx);
            }))
            .into_any_element(),
    );
    let content = DialogContent {
        title: words.setup_title().into(),
        body,
        footer,
        size: DialogSize::Wide,
    };
    Some(dialog(
        &state.dialog,
        content,
        tokens,
        window,
        compact,
        move |shell: &mut Shell, window, cx| shell.close_onboarding(visit, window, cx),
        cx,
    ))
}

fn step_body(
    open: Open,
    shell: &Shell,
    tokens: &Tokens,
    compact: bool,
    cx: &mut Context<'_, Shell>,
) -> Div {
    let words = shell.words.general();
    let (hint, action) = match open.step {
        Step::Theme => return theme_card(shell, tokens, compact, cx),
        Step::Machine => (words.setup_machine_hint(), words.setup_machine_action()),
        Step::Agents => (words.setup_providers_hint(), words.setup_providers_action()),
        Step::Project => (words.setup_projects_hint(), words.setup_projects_action()),
        Step::Orchestration => (words.setup_tools_hint(), words.setup_tools_action()),
        Step::Phone => (words.setup_phone_hint(), words.setup_phone_action()),
    };
    let enabled = open.step == Step::Machine || !shell.fleet.machines.is_empty();
    let direction = shell.reading_direction();
    div()
        .flex()
        .flex_col()
        .map(|step| match direction {
            ReadingDirection::LeftToRight => step.items_start(),
            ReadingDirection::RightToLeft => step.items_end(),
        })
        .gap(px(S2))
        .child(direction.align(div().type_(Type::Body)).child(hint))
        .child(
            outline_button("setup-step-action", action, enabled, tokens).when(enabled, |button| {
                button.on_click(cx.listener(move |shell, _event, window, cx| {
                    shell.open_onboarding_step(open, window, cx);
                }))
            }),
        )
}

fn label(shell: &Shell, step: Step) -> &'static str {
    let words = shell.words.general();
    match step {
        Step::Theme => words.setup_appearance(),
        Step::Machine => words.setup_machine(),
        Step::Agents => words.setup_providers(),
        Step::Project => words.setup_projects(),
        Step::Orchestration => words.setup_tools(),
        Step::Phone => words.setup_phone(),
    }
}
