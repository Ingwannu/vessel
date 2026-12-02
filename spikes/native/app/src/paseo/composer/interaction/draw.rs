//! The interaction panel only offers actions scoped to its captured surface.

use std::rc::Rc;

use gpui::{Context, Div, SharedString, Window, div, prelude::*, px};
use vessel_app_kit::{
    ButtonKind, ButtonState, ControlSizing, Tokens, Type, TypeExt as _, button_with_kind_at,
    theme::spacing,
};
use vessel_app_link::paseo::composer::interaction::{Kind, OptionLabel, Response};

use super::{ActionSummary, Card, Composer, Outcome, Surface};
use crate::paseo::composer::interaction::question::QuestionDraft;

// Leave room for a short plan and its decision row together.
const PERMISSION_VIEWPORT_HEIGHT: f32 = 192.0;

impl Composer {
    pub(in crate::paseo::composer) fn interaction_panel(
        &self,
        sizing: ControlSizing,
        tokens: &Tokens,
        cx: &mut Context<'_, Self>,
    ) -> Option<Div> {
        let source = self.controls.visible.as_ref()?;
        if !self.admits_control(source) {
            return None;
        }
        let stop = self.stop_row(source, sizing, tokens, cx);
        if self.controls.cards.is_empty()
            && self.controls.permission_notice.is_none()
            && stop.is_none()
        {
            return None;
        }
        let cards: Vec<_> = self
            .controls
            .cards
            .iter()
            .enumerate()
            .map(|(index, card)| self.permission_card(source, index, card, sizing, tokens, cx))
            .collect();
        Some(
            div()
                .flex()
                .flex_col()
                .gap(px(spacing::S2))
                .children(stop)
                .children(
                    self.controls
                        .permission_notice
                        .as_ref()
                        .map(|outcome| feedback(outcome, ActionSummary::Permission, tokens)),
                )
                .child(
                    div()
                        .id("paseo-permission-cards")
                        .max_h(px(PERMISSION_VIEWPORT_HEIGHT))
                        .overflow_y_scroll()
                        .flex()
                        .flex_col()
                        .gap(px(spacing::S2))
                        .children(cards),
                ),
        )
    }

    fn stop_row(
        &self,
        source: &Rc<Surface>,
        sizing: ControlSizing,
        tokens: &Tokens,
        cx: &mut Context<'_, Self>,
    ) -> Option<Div> {
        let stop = self.controls.stop.as_ref();
        if source.snapshot.active_turn.is_none() && stop.is_none() {
            return None;
        }
        let can_stop = stop.is_none()
            && !self
                .controls
                .cards
                .iter()
                .any(|card| matches!(card.outcome, Some(Outcome::Pending)));
        let source = Rc::clone(source);
        let button = control(
            "paseo-stop-agent",
            "Stop",
            ButtonKind::Outline,
            can_stop,
            sizing,
            tokens,
        )
        .debug_selector(|| "paseo-stop-agent".to_owned())
        .on_click(cx.listener(move |composer, _, _, cx| composer.stop_control(&source, cx)));
        Some(
            div()
                .flex()
                .items_center()
                .gap(px(spacing::S2))
                .child(button)
                .children(stop.map(|stop| feedback(&stop.outcome, ActionSummary::Stop, tokens))),
        )
    }

    fn permission_card(
        &self,
        source: &Rc<Surface>,
        index: usize,
        card: &Card,
        sizing: ControlSizing,
        tokens: &Tokens,
        cx: &mut Context<'_, Self>,
    ) -> Div {
        let permission = &card.permission;
        let frame = div()
            // GPUI measures scrollable content using its direct children's bounds.
            .flex_none()
            .flex()
            .flex_col()
            .min_w_0()
            .gap(px(spacing::S2))
            .p(px(spacing::S2))
            .bg(tokens.neutral.surface2)
            .rounded(px(spacing::S2))
            .child(
                div().type_(Type::Label).child(
                    permission
                        .title
                        .as_deref()
                        .unwrap_or(&permission.name)
                        .to_owned(),
                ),
            )
            .children(
                permission
                    .description
                    .as_deref()
                    .map(|description| div().type_(Type::Body).child(description.to_owned())),
            );
        let children = if let Some(question) = &card.question {
            self.question_rows(source, index, question, sizing, tokens, cx)
        } else if permission.kind == Kind::Question {
            div()
                .type_(Type::Body)
                .child("This request requires an unsupported input form.")
        } else {
            let details = if permission.kind == Kind::Plan {
                permission.plan()
            } else {
                None
            };
            div().children(
                details
                    .or_else(|| permission.details().map(str::to_owned))
                    .map(|text| div().type_(Type::Mono).min_w_0().child(text)),
            )
        };
        frame
            .child(children)
            .children(
                card.outcome
                    .as_ref()
                    .map(|outcome| feedback(outcome, ActionSummary::Permission, tokens)),
            )
            .child(self.permission_actions(source, index, card, sizing, tokens, cx))
    }

    fn permission_actions(
        &self,
        source: &Rc<Surface>,
        index: usize,
        card: &Card,
        sizing: ControlSizing,
        tokens: &Tokens,
        cx: &mut Context<'_, Self>,
    ) -> Div {
        let can_respond = card.outcome.is_none()
            && !self
                .controls
                .stop
                .as_ref()
                .is_some_and(|stop| matches!(stop.outcome, Outcome::Pending));
        let options = card_options(card, cx);
        let buttons: Vec<_> = options
            .into_iter()
            .enumerate()
            .map(|(choice, (label, primary, available))| {
                let source = Rc::clone(source);
                let id = SharedString::from(format!("paseo-permission-{index}-action-{choice}"));
                let debug = id.clone();
                control(
                    id,
                    label,
                    if primary {
                        ButtonKind::Primary
                    } else {
                        ButtonKind::Secondary
                    },
                    can_respond && available,
                    sizing,
                    tokens,
                )
                .debug_selector(move || debug.to_string())
                .on_click(cx.listener(move |composer, _, window, cx| {
                    composer.choose_response(&source, index, choice, window, cx);
                }))
            })
            .collect();
        div()
            .flex()
            .flex_wrap()
            .gap(px(spacing::S2))
            .children(buttons)
    }

    fn choose_response(
        &mut self,
        source: &Rc<Surface>,
        index: usize,
        choice: usize,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        if !self.admits_permission(source, index) {
            return;
        }
        if let Some(card) = self.controls.cards.get_mut(index)
            && let Some(response) = response_for(card, choice, window, cx)
        {
            self.respond_control(source, index, response, window, cx);
        } else {
            cx.notify();
        }
    }

    fn question_rows(
        &self,
        source: &Rc<Surface>,
        index: usize,
        draft: &QuestionDraft,
        sizing: ControlSizing,
        tokens: &Tokens,
        cx: &mut Context<'_, Self>,
    ) -> Div {
        let can_choose = self
            .controls
            .cards
            .get(index)
            .is_some_and(|card| card.outcome.is_none());
        let rows: Vec<_> = draft
            .form
            .questions
            .iter()
            .zip(&draft.inputs)
            .enumerate()
            .map(|(question, (prompt, input))| {
                let show_selected = prompt.multi_select() || !input.has_text(cx);
                let choices: Vec<_> = prompt
                    .options
                    .iter()
                    .enumerate()
                    .map(|(choice, option)| {
                        let id = SharedString::from(format!(
                            "paseo-question-{index}-{question}-choice-{choice}"
                        ));
                        let selected = show_selected && input.selected.contains(&choice);
                        let kind = if selected {
                            ButtonKind::Primary
                        } else {
                            ButtonKind::Outline
                        };
                        let action = control(
                            id.clone(),
                            option.label.clone(),
                            kind,
                            can_choose,
                            sizing,
                            tokens,
                        )
                        .debug_selector(move || id.to_string());
                        let source = Rc::clone(source);
                        let action =
                            action.on_click(cx.listener(move |composer, _, window, cx| {
                                composer
                                    .toggle_answer(&source, index, question, choice, window, cx);
                            }));
                        question_option(option, action)
                    })
                    .collect();
                div()
                    .flex()
                    .flex_col()
                    .gap(px(spacing::S2))
                    .child(div().type_(Type::Label).child(prompt.question.clone()))
                    .children(choices)
                    .children(input.element(tokens, sizing == ControlSizing::Touch, cx))
            })
            .collect();
        div().flex().flex_col().gap(px(spacing::S3)).children(rows)
    }

    fn toggle_answer(
        &mut self,
        source: &Rc<Surface>,
        card: usize,
        question: usize,
        choice: usize,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        if !self.admits_control(source) {
            return;
        }
        if let Some(card) = self.controls.cards.get_mut(card)
            && card.outcome.is_none()
            && let Some(draft) = &mut card.question
        {
            draft.toggle(question, choice, window, cx);
            cx.notify();
        }
    }
}

fn card_options(card: &Card, cx: &gpui::App) -> Vec<(String, bool, bool)> {
    let permission = &card.permission;
    if let Some(question) = &card.question {
        let dismiss = question
            .form
            .questions
            .iter()
            .find_map(|question| question.dismiss_label.as_deref())
            .unwrap_or("Decline");
        return vec![
            (dismiss.to_owned(), false, true),
            ("Submit answers".to_owned(), true, question.ready(cx)),
        ];
    }
    if permission.kind == Kind::Question {
        return vec![("Decline".to_owned(), false, true)];
    }
    if !permission.actions.is_empty() {
        return permission
            .actions
            .iter()
            .map(|action| {
                (
                    action.label.to_string(),
                    action.primary(),
                    action.response().is_some(),
                )
            })
            .collect();
    }
    if permission.kind == Kind::Unknown {
        return vec![("Decline".to_owned(), false, true)];
    }
    vec![
        ("Decline".to_owned(), false, true),
        ("Approve once".to_owned(), true, true),
    ]
}

fn response_for(
    card: &mut Card,
    choice: usize,
    window: &mut Window,
    cx: &mut gpui::App,
) -> Option<Response> {
    let permission = &card.permission;
    if permission.kind == Kind::Question {
        return match choice {
            0 => Some(Response::dismiss()),
            1 => card
                .question
                .as_mut()?
                .take_response(permission, window, cx),
            _ => None,
        };
    }
    if !permission.actions.is_empty() {
        return permission.actions.get(choice)?.response();
    }
    match choice {
        0 => Some(Response::decline()),
        1 if permission.kind != Kind::Unknown => Some(Response::allow_once()),
        _ => None,
    }
}

fn question_option(option: &OptionLabel, action: gpui::Stateful<Div>) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(spacing::S1))
        .child(action)
        .children(
            option
                .description
                .as_ref()
                .map(|text| div().type_(Type::Meta).child(text.clone())),
        )
        .children(
            option
                .preview
                .as_ref()
                .map(|text| div().type_(Type::Mono).child(text.clone())),
        )
}

fn feedback(outcome: &Outcome, action: ActionSummary, tokens: &Tokens) -> Div {
    let color = if matches!(outcome, Outcome::Failed(_)) {
        tokens.neutral.destructive
    } else {
        tokens.neutral.foreground_muted
    };
    div()
        .type_(Type::Meta)
        .text_color(color)
        .child(outcome.text(action))
}

fn control(
    id: impl Into<gpui::ElementId>,
    label: impl Into<SharedString>,
    kind: ButtonKind,
    available: bool,
    sizing: ControlSizing,
    tokens: &Tokens,
) -> gpui::Stateful<Div> {
    let state = if available {
        ButtonState::Enabled
    } else {
        ButtonState::Disabled
    };
    button_with_kind_at(id, label, kind, state, sizing, tokens)
        .focusable()
        .tab_stop(available)
}
