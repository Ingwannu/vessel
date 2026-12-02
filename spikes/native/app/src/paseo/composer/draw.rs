//! Present the real kit field with durable receipt and draft actions.

use gpui::{Context, Div, ExternalPaths, Window, div, prelude::*, px};
use vessel_app_kit::field::composer_hooks::{KeyAnswer, Pasted, hooked};
use vessel_app_kit::{
    ButtonKind, ButtonState, ControlSizing, Tokens, Type, TypeExt as _, button_with_kind_at,
    composer_card, theme::spacing, tokens,
};
use vessel_app_link::paseo::composer::{MAX_ATTACHMENTS, SendError};

use super::{AgentActivity, Composer, Notice, Phase};

impl Render for Composer {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let tokens = tokens(cx);
        let presentation = super::presentation::read(window, cx);
        let compact = presentation.compact;
        let sizing = ControlSizing::from_compact(compact);
        let layout = presentation.layout(window);
        if self.placeholder != presentation.placeholder {
            self.field
                .set_placeholder(&presentation.placeholder, window, cx);
            self.placeholder = presentation.placeholder;
        }
        let editor = self.field.composer_element(layout, &tokens, cx);
        let owner = cx.entity().downgrade();
        let editor = hooked(
            &self.field,
            editor,
            |_, _, _| KeyAnswer::Pass,
            move |pasted, _, cx| {
                owner
                    .update(cx, |composer, cx| composer.paste(pasted, cx))
                    .unwrap_or(KeyAnswer::Pass)
            },
        );
        div()
            .flex_none()
            .w_full()
            .when_some(presentation.width, |outer, points| {
                outer.max_w(px(f32::from(points))).mx_auto()
            })
            .p(px(spacing::S3))
            .child(
                composer_card(&tokens, compact)
                    .id("paseo-composer")
                    .on_drop(cx.listener(|composer, paths: &ExternalPaths, _, cx| {
                        composer.intake(vec![Pasted::Files(paths.paths().to_vec())], cx);
                    }))
                    .children(self.interaction_panel(sizing, &tokens, cx))
                    .child(editor)
                    .when(!self.attachments.is_empty(), |card| {
                        card.child(self.attachment_rows(sizing, &tokens, cx))
                    })
                    .when_some(self.feedback(&tokens), |card, feedback| {
                        card.child(feedback)
                    })
                    .child(self.actions(sizing, &tokens, cx)),
            )
    }
}

impl Composer {
    fn actions(&self, sizing: ControlSizing, tokens: &Tokens, cx: &mut Context<'_, Self>) -> Div {
        let attach = button_with_kind_at(
            "paseo-composer-attach",
            "Attach",
            ButtonKind::Ghost,
            enabled(self.editable() && self.attachments.len() < MAX_ATTACHMENTS),
            sizing,
            tokens,
        )
        .focusable()
        .tab_stop(true)
        .on_click(cx.listener(|composer, _, _, cx| composer.pick(cx)));
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(spacing::S2))
            .child(attach)
            .child(self.send_actions(sizing, tokens, cx))
    }

    fn send_actions(
        &self,
        sizing: ControlSizing,
        tokens: &Tokens,
        cx: &mut Context<'_, Self>,
    ) -> Div {
        let row = div().flex().items_center().gap(px(spacing::S2));
        match self.phase {
            Phase::Draft | Phase::Sending => {
                let can_submit = self.editable()
                    && self.admitted_generation().is_some()
                    && (!self.field.text(cx).trim().is_empty() || !self.attachments.is_empty());
                let label = if self.activity == AgentActivity::Running {
                    "Queue"
                } else {
                    "Send"
                };
                row.child(
                    button_with_kind_at(
                        "paseo-composer-send",
                        label,
                        ButtonKind::Primary,
                        enabled(can_submit),
                        sizing,
                        tokens,
                    )
                    .debug_selector(|| "paseo-composer-send".to_owned())
                    .focusable()
                    .tab_stop(true)
                    .role(gpui::Role::Button)
                    .aria_label(label)
                    .on_click(cx.listener(|composer, _, window, cx| {
                        composer.submit(composer.field.text(cx), window, cx);
                    })),
                )
            }
            Phase::Queued => row.child(
                button_with_kind_at(
                    "paseo-composer-cancel-queue",
                    "Cancel queue",
                    ButtonKind::Secondary,
                    ButtonState::Enabled,
                    sizing,
                    tokens,
                )
                .focusable()
                .tab_stop(true)
                .on_click(cx.listener(|composer, _, _, cx| composer.cancel_queue(cx))),
            ),
            Phase::Retry(_) => row
                .child(
                    button_with_kind_at(
                        "paseo-composer-discard",
                        "Discard",
                        ButtonKind::Ghost,
                        ButtonState::Enabled,
                        sizing,
                        tokens,
                    )
                    .focusable()
                    .tab_stop(true)
                    .on_click(cx.listener(|composer, _, window, cx| composer.discard(window, cx))),
                )
                .child(
                    button_with_kind_at(
                        "paseo-composer-retry",
                        "Retry",
                        ButtonKind::Primary,
                        enabled(self.admitted_generation().is_some()),
                        sizing,
                        tokens,
                    )
                    .focusable()
                    .tab_stop(true)
                    .on_click(cx.listener(|composer, _, window, cx| composer.retry(window, cx))),
                ),
        }
    }

    fn feedback(&self, tokens: &Tokens) -> Option<Div> {
        let (text, color) = match (&self.phase, &self.notice) {
            (Phase::Sending, _) => ("Sending…".to_owned(), tokens.neutral.foreground_muted),
            (Phase::Queued, _) => (
                "Queued until the agent is ready.".to_owned(),
                tokens.neutral.foreground_muted,
            ),
            (_, Some(Notice::Sent)) => ("Sent".to_owned(), tokens.neutral.foreground_muted),
            (_, Some(Notice::DaemonQueued)) => (
                "Accepted by the daemon queue.".to_owned(),
                tokens.neutral.foreground_muted,
            ),
            (_, Some(Notice::MayHaveSent(SendError::Refused(why)))) => {
                (format!("Send refused: {why}"), tokens.neutral.destructive)
            }
            (_, Some(Notice::MayHaveSent(why))) => (
                format!("Send could not be confirmed. {why}"),
                tokens.neutral.destructive,
            ),
            (_, Some(Notice::Problem(why))) => (why.clone(), tokens.neutral.destructive),
            (Phase::Draft, None) if self.picking => (
                "Reading attachments…".to_owned(),
                tokens.neutral.foreground_muted,
            ),
            (Phase::Draft, None) if self.admitted_generation().is_none() => (
                "Waiting for the agent connection…".to_owned(),
                tokens.neutral.foreground_muted,
            ),
            (Phase::Draft | Phase::Retry(_), None) => return None,
        };
        Some(div().type_(Type::Meta).text_color(color).child(text))
    }

    fn attachment_rows(
        &self,
        sizing: ControlSizing,
        tokens: &Tokens,
        cx: &mut Context<'_, Self>,
    ) -> Div {
        div().flex().flex_wrap().gap(px(spacing::S2)).children(
            self.attachments
                .iter()
                .enumerate()
                .map(|(index, attachment)| {
                    div()
                        .flex()
                        .items_center()
                        .max_w_full()
                        .gap(px(spacing::S1))
                        .child(
                            div()
                                .min_w_0()
                                .truncate()
                                .type_(Type::Meta)
                                .child(attachment.name().to_owned()),
                        )
                        .child(
                            button_with_kind_at(
                                ("paseo-composer-remove", index),
                                "Remove",
                                ButtonKind::Ghost,
                                enabled(self.editable()),
                                sizing,
                                tokens,
                            )
                            .focusable()
                            .tab_stop(true)
                            .aria_label(format!("Remove {}", attachment.name()))
                            .on_click(
                                cx.listener(move |composer, _, _, cx| composer.remove(index, cx)),
                            ),
                        )
                }),
        )
    }
}

fn enabled(is_enabled: bool) -> ButtonState {
    if is_enabled {
        ButtonState::Enabled
    } else {
        ButtonState::Disabled
    }
}
