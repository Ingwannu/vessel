//! Show both commit scopes as explicit actions. The kit keeps the message
//! editor in place while the daemon decides whether the commit succeeded.

use std::rc::Rc;

use gpui::{
    AnyElement, Context, Div, IntoElement as _, ParentElement as _, Stateful,
    StatefulInteractiveElement as _, Styled as _, Window, div, px,
};
use vessel_app_kit::theme::spacing::{S1, S2, S3};
use vessel_app_kit::ui::FluentBuilder as _;
use vessel_app_kit::{
    ButtonKind, ButtonState, Tokens, Type, TypeExt as _, breakpoint, button_with_kind,
};
use vessel_app_link::paseo::changes::{CommitScope, GitStatus};
use vessel_app_view::Lang;
use vessel_proto::workspace::CommitMessage;

use super::{Changes, Failure, Issue, Workspace};
use crate::areas::workspace::note_row;

impl Changes {
    pub(in crate::paseo::changes) fn commit_trigger(
        &self,
        status: &GitStatus,
        ready: bool,
        tokens: &Tokens,
        cx: &mut Context<'_, Self>,
    ) -> Stateful<Div> {
        let ready = ready
            && self
                .workspace
                .as_ref()
                .is_some_and(|workspace| self.commit.can_open(workspace, status));
        button_with_kind(
            "paseo-changes-commit",
            self.lang.git_labels().commit_title,
            ButtonKind::Ghost,
            button_state(ready),
            tokens,
        )
        .when(ready, |button| {
            button.on_click(cx.listener(|this, _event, window, cx| this.open_commit(window, cx)))
        })
    }

    pub(in crate::paseo::changes) fn commit_form(
        &self,
        tokens: &Tokens,
        window: &Window,
        cx: &mut Context<'_, Self>,
    ) -> Option<AnyElement> {
        let shown = self.commit.open.as_ref()?;
        let draft = self.commit.drafts.get(shown.as_ref())?;
        let raw = draft.field.text(cx);
        let message = raw.trim();
        let parsed = message.parse::<CommitMessage>();
        let ready = parsed.is_ok() && self.commit_client(cx).is_some();
        let pending = self.commit.pending_for(shown);
        let validation = parsed.err().filter(|_| !message.is_empty());
        Some(
            div()
                .flex()
                .flex_col()
                .gap(px(S2))
                .px(px(S3))
                .py(px(S2))
                .border_b_1()
                .border_color(tokens.neutral.border)
                .bg(tokens.neutral.surface1)
                .child(
                    div()
                        .type_(Type::Body)
                        .text_color(tokens.neutral.foreground)
                        .child(self.lang.git_labels().message),
                )
                .child(draft.field.element(tokens, breakpoint::phone(window), cx))
                .children(validation.map(|error| issue_line(&error.to_string(), tokens)))
                .children(
                    draft
                        .issue
                        .as_ref()
                        .map(|issue| issue_line(&issue_message(self.lang, issue), tokens)),
                )
                .when(pending, |form| {
                    form.child(
                        div()
                            .type_(Type::Meta)
                            .text_color(tokens.neutral.foreground_muted)
                            .child(self.lang.git_labels().busy),
                    )
                })
                .child(self.commit_buttons(shown, ready, pending, tokens, cx))
                .into_any_element(),
        )
    }

    fn commit_buttons(
        &self,
        shown: &Rc<Workspace>,
        ready: bool,
        pending: bool,
        tokens: &Tokens,
        cx: &mut Context<'_, Self>,
    ) -> Div {
        let dismiss = Rc::clone(shown);
        let mut buttons = div().flex().flex_wrap().gap(px(S1)).child(
            button_with_kind(
                "paseo-changes-commit-cancel",
                self.lang.git_labels().cancel,
                ButtonKind::Ghost,
                button_state(!pending),
                tokens,
            )
            .when(!pending, |button| {
                button.on_click(cx.listener(move |this, _event, _window, cx| {
                    this.close_commit(&dismiss, cx);
                }))
            }),
        );
        for (id, scope, style) in [
            (
                "paseo-changes-commit-staged",
                CommitScope::Staged,
                ButtonKind::Primary,
            ),
            (
                "paseo-changes-commit-all",
                CommitScope::All,
                ButtonKind::Secondary,
            ),
        ] {
            let shown = Rc::clone(shown);
            buttons = buttons.child(
                button_with_kind(
                    id,
                    scope_label(self.lang, scope),
                    style,
                    button_state(ready),
                    tokens,
                )
                .when(ready, |button| {
                    button.on_click(cx.listener(move |this, _event, _window, cx| {
                        this.submit_commit(&shown, scope, cx);
                    }))
                }),
            );
        }
        buttons
    }

    pub(in crate::paseo::changes) fn commit_success(&self, tokens: &Tokens) -> Option<Div> {
        let workspace = self.workspace.as_ref()?;
        if self.commit.committed.as_ref() != Some(workspace) {
            return None;
        }
        let text = match self.lang {
            Lang::En => "Commit created.",
            Lang::Ko => "커밋을 만들었습니다.",
        };
        Some(note_row(text.to_owned(), tokens).text_color(tokens.st_ready))
    }
}

fn button_state(ready: bool) -> ButtonState {
    if ready {
        ButtonState::Enabled
    } else {
        ButtonState::Disabled
    }
}

fn scope_label(lang: Lang, scope: CommitScope) -> &'static str {
    match (lang, scope) {
        (Lang::En, CommitScope::Staged) => "Commit staged",
        (Lang::En, CommitScope::All) => "Stage all and commit",
        (Lang::Ko, CommitScope::Staged) => "스테이징된 변경 커밋",
        (Lang::Ko, CommitScope::All) => "모두 스테이징하고 커밋",
    }
}

fn issue_message(lang: Lang, failure: &Failure) -> String {
    let description = match &failure.issue {
        Issue::Refused(detail) => detail.clone(),
        Issue::Unknown(detail) => {
            let note = match lang {
                Lang::En => "Commit outcome unknown. Check Git history before retrying.",
                Lang::Ko => {
                    "커밋 결과를 확인할 수 없습니다. 다시 시도하기 전에 Git 기록을 확인하세요."
                }
            };
            format!("{note} {detail}")
        }
    };
    match (failure.scope, lang) {
        (CommitScope::Staged, Lang::En | Lang::Ko) => description,
        (CommitScope::All, Lang::En) => {
            format!("{description} Some changes may already be staged.")
        }
        (CommitScope::All, Lang::Ko) => {
            format!("{description} 일부 변경 사항이 이미 스테이징되었을 수 있습니다.")
        }
    }
}

fn issue_line(text: &str, tokens: &Tokens) -> Div {
    div()
        .type_(Type::Meta)
        .text_color(tokens.neutral.destructive)
        .child(text.to_owned())
}
