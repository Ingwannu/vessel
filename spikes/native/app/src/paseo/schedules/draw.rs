//! Schedules presentation using the native kit's fields, actions and tokens.
use gpui::prelude::*;
use gpui::{ClickEvent, Context, Div, ElementId, SharedString, Stateful, Window, div, px};
use vessel_app_kit::{
    self as kit, ButtonKind, ButtonState, Tokens, Type, TypeExt as _, button_with_kind,
    theme::spacing,
};
use vessel_app_link::paseo::schedules::{Cadence, Run, RunStatus, Status, Summary, Target};

use super::{Action, Detail, Pending, Schedules};

mod editor;

impl Render for Schedules {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let tokens = Tokens::of(kit::scheme_of(window.appearance()));
        let header = kit::screen_header("Schedules", Vec::new(), &tokens, false);
        let status = match self.pending {
            Some(Pending::Read) => Some("Loading schedules…"),
            Some(Pending::Write) => Some("Saving…"),
            None if self.generation.is_none() && self.connection_error.is_none() => {
                Some("Connecting to the selected host…")
            }
            None => None,
        };
        let mut content = column()
            .id("paseo-schedules-scroll")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .p(px(spacing::S6))
            .children(
                self.host
                    .as_ref()
                    .map(|host| muted(host.to_string(), &tokens)),
            )
            .children(status.map(|text| muted(text, &tokens)))
            .children(
                self.connection_error
                    .as_ref()
                    .map(|error| warning(error, &tokens)),
            )
            .children(self.error.as_ref().map(|error| warning(error, &tokens)));
        if self.unconfirmed {
            content = content.child(
                bar()
                    .child(warning("The previous write may have completed. Refresh and check its result before submitting again.", &tokens))
                    .child(button("schedule-review", "Check latest schedules", ButtonKind::Secondary, self.enabled(), &tokens, cx,
                        |view, _, cx| view.reconcile(cx))),
            );
        }
        let body = if let Some(form) = &self.form {
            editor::draw(self, form, &tokens, window, cx)
        } else if let Some(detail) = &self.detail {
            detail_view(self, detail, &tokens, cx).into_any_element()
        } else {
            list(self, &tokens, cx).into_any_element()
        };
        column()
            .size_full()
            .gap(px(spacing::S0))
            .bg(tokens.neutral.surface0)
            .text_color(tokens.neutral.foreground)
            .child(header)
            .child(content.child(body))
    }
}

impl Schedules {
    fn enabled(&self) -> bool {
        self.generation.is_some() && self.pending.is_none()
    }

    pub(super) fn can_write(&self) -> bool {
        self.enabled() && !self.unconfirmed
    }

    fn back(&mut self, cx: &mut Context<'_, Self>) {
        self.detail = None;
        self.error = None;
        self.start(Action::List, cx);
        cx.notify();
    }

    fn reconcile(&mut self, cx: &mut Context<'_, Self>) {
        self.form = None;
        self.detail = None;
        self.start(Action::Reconcile, cx);
        cx.notify();
    }
}

fn list(view: &Schedules, tokens: &Tokens, cx: &mut Context<'_, Schedules>) -> Div {
    let actions = bar()
        .child(button(
            "schedule-refresh",
            "Refresh",
            ButtonKind::Secondary,
            view.enabled(),
            tokens,
            cx,
            |view, _, cx| view.refresh(cx),
        ))
        .child(button(
            "schedule-new",
            "New schedule",
            ButtonKind::Primary,
            view.can_write(),
            tokens,
            cx,
            Schedules::open_editor,
        ));
    let empty = view.rows.is_empty() && view.enabled() && view.error.is_none();
    column()
        .child(actions)
        .children(empty.then(|| muted("No schedules on this host", tokens)))
        .children(
            view.rows
                .iter()
                .map(|row| list_row(row, view.enabled(), tokens, cx)),
        )
}

fn list_row(
    summary: &Summary,
    enabled: bool,
    tokens: &Tokens,
    cx: &mut Context<'_, Schedules>,
) -> Div {
    let id = summary.id.clone();
    column()
        .child(
            bar()
                .justify_between()
                .child(button(
                    SharedString::from(format!("paseo-schedule-open-{}", id.as_str())),
                    title(summary),
                    ButtonKind::Outline,
                    enabled,
                    tokens,
                    cx,
                    move |view, _, cx| view.start(Action::Inspect(id.clone()), cx),
                ))
                .child(status_badge(summary.status, tokens)),
        )
        .child(muted(describe_cadence(&summary.cadence), tokens))
        .px(px(spacing::S3))
        .py(px(spacing::S2))
        .rounded(px(kit::theme::radius::MD))
        .border_1()
        .border_color(tokens.border_subtle)
}

fn detail_view(
    view: &Schedules,
    detail: &Detail,
    tokens: &Tokens,
    cx: &mut Context<'_, Schedules>,
) -> Div {
    let summary = &detail.summary;
    let actions = bar()
        .child(button(
            "schedule-back",
            "Back to schedules",
            ButtonKind::Ghost,
            view.enabled(),
            tokens,
            cx,
            |view, _, cx| view.back(cx),
        ))
        .child(button(
            "schedule-refresh",
            "Refresh",
            ButtonKind::Secondary,
            view.enabled(),
            tokens,
            cx,
            |view, _, cx| view.refresh(cx),
        ))
        .child(button(
            "schedule-edits",
            "Edit",
            ButtonKind::Secondary,
            view.can_write(),
            tokens,
            cx,
            Schedules::open_editor,
        ))
        .children(status_action(summary.status).map(|label| {
            button(
                "schedule-status-change",
                label,
                ButtonKind::Secondary,
                view.can_write(),
                tokens,
                cx,
                |view, _, cx| view.change_status(cx),
            )
        }))
        .child(button(
            "schedule-history",
            "View runs",
            ButtonKind::Secondary,
            view.enabled(),
            tokens,
            cx,
            |view, _, cx| view.history(cx),
        ));
    column()
        .child(actions)
        .child(
            bar()
                .child(heading(title(summary)))
                .child(status_badge(summary.status, tokens)),
        )
        .child(schedule_facts(summary, tokens))
        .child(fact("Prompt", summary.prompt.clone(), tokens))
        .children(detail.show_history.then(|| history(detail, tokens, cx)))
}

fn schedule_facts(summary: &Summary, tokens: &Tokens) -> Div {
    let target = match &summary.target {
        Target::Agent { agent_id } => format!("Existing agent · {agent_id}"),
        Target::NewAgent { config } => format!("New {} agent · {}", config.provider, config.cwd),
    };
    column()
        .child(fact("Cadence", describe_cadence(&summary.cadence), tokens))
        .child(fact("Target", target, tokens))
        .children(
            summary
                .next_run_at
                .as_ref()
                .map(|date| fact("Next run", date.clone(), tokens)),
        )
        .children(
            summary
                .last_run_at
                .as_ref()
                .map(|date| fact("Last run", date.clone(), tokens)),
        )
        .children(
            summary
                .expires_at
                .as_ref()
                .map(|date| fact("Expiry", date.clone(), tokens)),
        )
        .children(
            summary
                .max_runs
                .map(|cap| fact("Max runs", cap.to_string(), tokens)),
        )
}

fn history(detail: &Detail, tokens: &Tokens, cx: &mut Context<'_, Schedules>) -> Div {
    if let Some(run) = detail
        .runs
        .iter()
        .find(|run| Some(run.id.as_str()) == detail.run.as_deref())
    {
        return run_detail(run, tokens, cx);
    }
    column()
        .child(heading("Run history"))
        .children(detail.runs.is_empty().then(|| muted("No runs yet", tokens)))
        .children(detail.runs.iter().rev().map(|run| {
            let id = run.id.clone();
            bar().child(button(
                SharedString::from(format!("paseo-schedule-run-{}", run.id)),
                format!("{} · {}", run_status(run.status), run.started_at),
                ButtonKind::Outline,
                true,
                tokens,
                cx,
                move |view, _, cx| view.select_run(Some(id.clone()), cx),
            ))
        }))
}

fn run_detail(run: &Run, tokens: &Tokens, cx: &mut Context<'_, Schedules>) -> Div {
    column()
        .child(bar().child(button(
            "schedule-runs-back",
            "Back to runs",
            ButtonKind::Ghost,
            true,
            tokens,
            cx,
            |view, _, cx| view.select_run(None, cx),
        )))
        .child(heading(run_status(run.status)))
        .child(fact("Due", run.scheduled_for.clone(), tokens))
        .child(fact("Started", run.started_at.clone(), tokens))
        .children(
            run.ended_at
                .as_ref()
                .map(|date| fact("Ended", date.clone(), tokens)),
        )
        .children(
            run.agent_id
                .as_ref()
                .map(|id| fact("Agent ID", id.clone(), tokens)),
        )
        .children(
            run.workspace_id
                .as_ref()
                .map(|id| fact("Workspace ID", id.clone(), tokens)),
        )
        .children(
            run.error
                .as_ref()
                .map(|error| fact("Run error", error.clone(), tokens)),
        )
        .children(
            run.output
                .as_ref()
                .map(|output| fact("Run output", output.clone(), tokens)),
        )
}

impl Schedules {
    fn select_run(&mut self, id: Option<String>, cx: &mut Context<'_, Self>) {
        if let Some(detail) = &mut self.detail {
            detail.run = id;
            cx.notify();
        }
    }
}

fn status_action(status: Status) -> Option<&'static str> {
    match status {
        Status::Active => Some("Pause"),
        Status::Paused => Some("Resume"),
        Status::Completed => None,
    }
}

fn status_badge(status: Status, tokens: &Tokens) -> Div {
    let label = match status {
        Status::Active => "Active",
        Status::Paused => "Paused",
        Status::Completed => "Completed",
    };
    muted(label, tokens)
        .rounded(px(kit::theme::radius::MD))
        .px(px(spacing::S3))
        .py(px(spacing::S1))
        .bg(tokens.neutral.surface2)
}

fn run_status(status: RunStatus) -> &'static str {
    match status {
        RunStatus::Running => "Running",
        RunStatus::Succeeded => "Succeeded",
        RunStatus::Failed => "Failed",
    }
}

fn title(summary: &Summary) -> String {
    summary.name.clone().unwrap_or_else(|| {
        match &summary.target {
            Target::Agent { .. } => "Heartbeat",
            Target::NewAgent { .. } => "Untitled schedule",
        }
        .into()
    })
}

fn describe_cadence(cadence: &Cadence) -> String {
    match cadence {
        Cadence::Cron {
            expression,
            timezone,
        } => format!("{expression} · {}", timezone.as_deref().unwrap_or("UTC")),
        Cadence::Every { every_ms } => format!("Every {every_ms} ms"),
    }
}

fn column() -> Div {
    div().flex().flex_col().min_w_0().gap(px(spacing::S3))
}

fn bar() -> Div {
    div().flex().flex_wrap().items_center().gap(px(spacing::S2))
}

fn heading(text: impl Into<SharedString>) -> Div {
    div()
        .type_(Type::Title)
        .whitespace_normal()
        .child(text.into())
}

fn muted(text: impl Into<SharedString>, tokens: &Tokens) -> Div {
    div()
        .type_(Type::Meta)
        .whitespace_normal()
        .text_color(tokens.neutral.foreground_muted)
        .child(text.into())
}

fn warning(text: impl AsRef<str>, tokens: &Tokens) -> Div {
    div()
        .type_(Type::Body)
        .whitespace_normal()
        .text_color(tokens.danger)
        .child(text.as_ref().to_owned())
}

fn fact(label: &'static str, value: String, tokens: &Tokens) -> Div {
    div().flex().flex_col().child(muted(label, tokens)).child(
        div()
            .type_(Type::Body)
            .whitespace_normal()
            .text_color(tokens.neutral.foreground)
            .child(value),
    )
}

fn button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    kind: ButtonKind,
    enabled: bool,
    tokens: &Tokens,
    cx: &mut Context<'_, Schedules>,
    action: impl Fn(&mut Schedules, &mut Window, &mut Context<'_, Schedules>) + 'static,
) -> Stateful<Div> {
    let state = if enabled {
        ButtonState::Enabled
    } else {
        ButtonState::Disabled
    };
    let button = button_with_kind(id, label, kind, state, tokens);
    if enabled {
        button.on_click(cx.listener(move |view, _: &ClickEvent, window, cx| {
            if view.enabled() {
                action(view, window, cx);
            }
        }))
    } else {
        button
    }
}
