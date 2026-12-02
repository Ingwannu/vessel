//! Schedule form layout. Launch fields stay with the draft while toggling
//! cadence and destination, so changing one choice never discards text.
use gpui::prelude::*;
use gpui::{AnyElement, Context, Div, Window, div, px};
use vessel_app_kit::{ButtonKind, TextField, Tokens, Type, TypeExt as _, theme::spacing};
use vessel_app_link::paseo::schedules::Isolation;

use super::{Schedules, bar, button, column, heading, muted};
use crate::paseo::schedules::form::{CadenceKind, Destination, Editor};

pub(super) fn draw(
    view: &Schedules,
    form: &Editor,
    tokens: &Tokens,
    window: &mut Window,
    cx: &mut Context<'_, Schedules>,
) -> AnyElement {
    let narrow = vessel_app_kit::breakpoint::phone(window);
    let title = if form.is_new() {
        "New schedule"
    } else {
        "Edit schedule"
    };
    let actions = bar()
        .child(button(
            "schedule-form-cancel",
            "Cancel",
            ButtonKind::Ghost,
            view.enabled(),
            tokens,
            cx,
            |view, _, cx| view.close_editor(cx),
        ))
        .child(button(
            "schedule-save",
            "Save schedule",
            ButtonKind::Primary,
            view.can_write(),
            tokens,
            cx,
            |view, _, cx| view.submit(cx),
        ));
    let editable = view.can_write();
    column()
        .child(heading(title))
        .child(actions)
        .child(field("Name", &form.fields.name, tokens, narrow, cx))
        .child(field("Prompt", &form.fields.prompt, tokens, narrow, cx))
        .child(cadence(form, editable, tokens, narrow, cx))
        .child(target(form, editable, tokens, narrow, cx))
        .child(field("Max runs", &form.fields.max_runs, tokens, narrow, cx))
        .child(field("Expiry", &form.fields.expiry, tokens, narrow, cx))
        .children(form.is_new().then(|| {
            button(
                "schedule-run-on-create",
                switch_label("Run after saving", form.run_now),
                ButtonKind::Secondary,
                editable,
                tokens,
                cx,
                |view, _, cx| {
                    if let Some(form) = view.form.as_mut() {
                        form.run_now = !form.run_now;
                        cx.notify();
                    }
                },
            )
        }))
        .into_any_element()
}

fn cadence(
    form: &Editor,
    enabled: bool,
    tokens: &Tokens,
    narrow: bool,
    cx: &mut Context<'_, Schedules>,
) -> Div {
    let switches = bar()
        .child(choice(
            "schedule-cron",
            "Cron",
            form.cadence == CadenceKind::Cron,
            enabled,
            tokens,
            cx,
            |form| form.cadence = CadenceKind::Cron,
        ))
        .child(choice(
            "schedule-interval",
            "Interval",
            form.cadence == CadenceKind::Interval,
            enabled,
            tokens,
            cx,
            |form| form.cadence = CadenceKind::Interval,
        ));
    let rule = match form.cadence {
        CadenceKind::Cron => column()
            .child(field(
                "Cron expression",
                &form.fields.cron,
                tokens,
                narrow,
                cx,
            ))
            .child(field("Time zone", &form.fields.zone, tokens, narrow, cx)),
        CadenceKind::Interval => column().child(field(
            "Interval in milliseconds",
            &form.fields.interval,
            tokens,
            narrow,
            cx,
        )),
    };
    column()
        .child(muted("Cadence", tokens))
        .child(switches)
        .child(rule)
}

fn target(
    form: &Editor,
    enabled: bool,
    tokens: &Tokens,
    narrow: bool,
    cx: &mut Context<'_, Schedules>,
) -> Div {
    let mut body = column().child(muted("Target", tokens));
    if form.is_new() {
        body = body.child(
            bar()
                .child(choice(
                    "schedule-target-new",
                    "New agent",
                    form.destination == Destination::NewAgent,
                    enabled,
                    tokens,
                    cx,
                    |form| form.destination = Destination::NewAgent,
                ))
                .child(choice(
                    "schedule-target-existing",
                    "Existing agent",
                    form.destination == Destination::ExistingAgent,
                    enabled,
                    tokens,
                    cx,
                    |form| form.destination = Destination::ExistingAgent,
                )),
        );
    }
    match form.destination {
        Destination::NewAgent => body.child(new_agent(form, enabled, tokens, narrow, cx)),
        Destination::ExistingAgent if form.is_new() => {
            body.child(field("Agent ID", &form.fields.agent, tokens, narrow, cx))
        }
        Destination::ExistingAgent => body.child(
            div()
                .type_(Type::Body)
                .child(format!("Existing agent · {}", form.fields.agent.text(cx))),
        ),
    }
}

fn new_agent(
    form: &Editor,
    enabled: bool,
    tokens: &Tokens,
    narrow: bool,
    cx: &mut Context<'_, Schedules>,
) -> Div {
    let fields = &form.fields;
    column()
        .child(field("Provider", &fields.provider, tokens, narrow, cx))
        .child(field("Working directory", &fields.cwd, tokens, narrow, cx))
        .child(field("Model", &fields.model, tokens, narrow, cx))
        .child(field("Mode", &fields.mode, tokens, narrow, cx))
        .child(field(
            "Thinking option",
            &fields.thinking,
            tokens,
            narrow,
            cx,
        ))
        .child(muted("Isolation", tokens))
        .child(
            bar()
                .child(choice(
                    "schedule-local",
                    "Local",
                    form.isolation == Isolation::Local,
                    enabled,
                    tokens,
                    cx,
                    |form| form.isolation = Isolation::Local,
                ))
                .child(choice(
                    "schedule-worktree",
                    "Worktree",
                    form.isolation == Isolation::Worktree,
                    enabled,
                    tokens,
                    cx,
                    |form| form.isolation = Isolation::Worktree,
                )),
        )
        .child(bar().child(button(
            "schedule-archive",
            switch_label("Archive on finish", form.archive),
            ButtonKind::Secondary,
            enabled,
            tokens,
            cx,
            |view, _, cx| {
                if let Some(form) = view.form.as_mut() {
                    form.archive = !form.archive;
                    cx.notify();
                }
            },
        )))
}

fn choice(
    id: &'static str,
    label: &'static str,
    selected: bool,
    enabled: bool,
    tokens: &Tokens,
    cx: &mut Context<'_, Schedules>,
    select: impl Fn(&mut Editor) + 'static,
) -> impl IntoElement {
    let kind = if selected {
        ButtonKind::Primary
    } else {
        ButtonKind::Secondary
    };
    button(
        id,
        label,
        kind,
        enabled && !selected,
        tokens,
        cx,
        move |view, _, cx| {
            if let Some(form) = view.form.as_mut() {
                select(form);
                cx.notify();
            }
        },
    )
}

fn field(
    label: &'static str,
    field: &TextField,
    tokens: &Tokens,
    narrow: bool,
    cx: &mut gpui::App,
) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(spacing::S1))
        .child(muted(label, tokens))
        .child(field.element(tokens, narrow, cx))
}

fn switch_label(label: &str, value: bool) -> String {
    if value {
        format!("{label} · On")
    } else {
        format!("{label} · Off")
    }
}
