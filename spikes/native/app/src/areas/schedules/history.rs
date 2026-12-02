//! Read-only run history. Recorded chat lookup belongs to the dialog visit
//! and uses the shared navigation path on the original admission.
use crate::shell::Shell;
use std::sync::Arc;
use vessel_app_kit::{
    self as kit, ButtonKind, ButtonState, ControlSizing, Tokens, Type, TypeExt as _,
    dialog::{DialogContent, DialogSize},
    theme::spacing,
    ui::{
        AnyElement, Context, Div, InteractiveElement as _, IntoElement as _, ParentElement as _,
        SharedString, StatefulInteractiveElement as _, Styled as _, Window, div, px,
    },
};
use vessel_app_link::{Command, sessions::Failure};
use vessel_app_view::schedules::{
    history::{
        presentation::{Inspection, Page, Run},
        reader::Visit,
    },
    page::{Body, Intent},
    presentation::Notice,
};
use vessel_app_view::sessions::NavigationTicket;
use vessel_proto::automation::RunNumber;

pub(super) fn open(
    shell: &mut Shell,
    intent: &Intent,
    window: &mut Window,
    cx: &mut Context<'_, Shell>,
) {
    let area = &mut shell.areas.schedules;
    if !intent.is_current(&area.data.page) || area.ui.deleting.is_some() {
        return;
    }
    let Some(row) = area.data.page.row(intent.key()) else {
        return;
    };
    let Some(request) = area.data.history.open(&row) else {
        let _changed = shell.schedules_changed(cx);
        cx.notify();
        return;
    };
    shell.stop_history_navigation();
    let area = &mut shell.areas.schedules;
    area.ui.history_open_failure = None;
    if area.ui.history.take().is_some() {
        area.ui.history_dialog.dismissed(window, cx);
    }
    area.ui.history = area.data.history.visit();
    area.ui.history_dialog.focus(window, cx);
    shell.command(Command::Schedules((&request).into()));
    let _changed = shell.schedules_changed(cx);
    cx.notify();
}
fn close(shell: &mut Shell, visit: Visit, window: &mut Window, cx: &mut Context<'_, Shell>) {
    let area = &mut shell.areas.schedules;
    if area.ui.history != Some(visit) || !area.data.history.close(visit) {
        return;
    }
    area.ui.history = None;
    area.ui.history_open_failure = None;
    area.ui.history_dialog.dismissed(window, cx);
    shell.stop_history_navigation();
    let _changed = shell.schedules_changed(cx);
    cx.notify();
}
fn refresh(shell: &mut Shell, visit: Visit, cx: &mut Context<'_, Shell>) {
    if shell.areas.schedules.ui.history != Some(visit) {
        return;
    }
    if let Some(request) = shell.areas.schedules.data.history.retry(visit) {
        shell.command(Command::Schedules((&request).into()));
    }
    let _changed = shell.schedules_changed(cx);
    cx.notify();
}
fn inspect(shell: &mut Shell, visit: Visit, number: RunNumber, cx: &mut Context<'_, Shell>) {
    let area = &mut shell.areas.schedules;
    if area.ui.history == Some(visit) && area.data.history.inspect_run(visit, number) {
        let _changed = shell.schedules_changed(cx);
        cx.notify();
    }
}

fn back(shell: &mut Shell, visit: Visit, cx: &mut Context<'_, Shell>) {
    let area = &mut shell.areas.schedules;
    if area.ui.history == Some(visit) && area.data.history.back_to_runs(visit) {
        let _changed = shell.schedules_changed(cx);
        cx.notify();
    }
}

pub(super) fn render(
    shell: &Shell,
    tokens: &Tokens,
    window: &Window,
    touch: bool,
    cx: &mut Context<'_, Shell>,
) -> Option<AnyElement> {
    let area = &shell.areas.schedules;
    let visit = area.ui.history?;
    if area.data.history.visit() != Some(visit) {
        return None;
    }
    let title = match &area.data.history_cache {
        Ok(Some(page)) => SharedString::from(Arc::clone(&page.title)),
        Ok(None) | Err(_) => shell.words.schedules().history_heading().into(),
    };
    let close_button = kit::button_with_kind_at(
        "history-close",
        shell.words.schedules().history_close(),
        ButtonKind::Secondary,
        ButtonState::Enabled,
        ControlSizing::from_compact(touch),
        tokens,
    )
    .on_click(cx.listener(move |shell, _, window, cx| close(shell, visit, window, cx)));
    let enabled = area.data.history.can_retry(visit);
    let mut refresh_button = kit::button_with_kind_at(
        "history-refresh",
        shell.words.schedules().history_refresh(),
        ButtonKind::Ghost,
        if enabled {
            ButtonState::Enabled
        } else {
            ButtonState::Disabled
        },
        ControlSizing::from_compact(touch),
        tokens,
    )
    .debug_selector(|| "history-refresh".to_owned());
    if enabled {
        refresh_button =
            refresh_button.on_click(cx.listener(move |shell, _, _, cx| refresh(shell, visit, cx)));
    }
    let mut footer = Vec::new();
    if area.data.history.inspected_number().is_some() {
        footer.push(
            kit::button_with_kind_at(
                "history-back-to-runs",
                shell.words.schedules().history_back_to_runs(),
                ButtonKind::Secondary,
                ButtonState::Enabled,
                ControlSizing::from_compact(touch),
                tokens,
            )
            .debug_selector(|| "history-back-to-runs".to_owned())
            .on_click(cx.listener(move |shell, _, _, cx| back(shell, visit, cx)))
            .into_any_element(),
        );
    }
    footer.extend([
        close_button.into_any_element(),
        refresh_button.into_any_element(),
    ]);
    Some(kit::dialog(
        &area.ui.history_dialog,
        DialogContent {
            title,
            body: body(shell, tokens, touch, cx),
            footer,
            size: DialogSize::Normal,
        },
        tokens,
        window,
        touch,
        move |shell, window, cx| close(shell, visit, window, cx),
        cx,
    ))
}
fn body(shell: &Shell, tokens: &Tokens, touch: bool, cx: &mut Context<'_, Shell>) -> AnyElement {
    let cache = &shell.areas.schedules.data.history_cache;
    let page = match cache {
        Ok(Some(page)) => page,
        Ok(None) => return div().into_any_element(),
        Err(notice) => return super::draw::row_notice(notice, tokens).into_any_element(),
    };
    if let Some(inspection) = &page.inspection {
        return div()
            .flex()
            .flex_col()
            .gap(px(spacing::S3))
            .children(
                page.notice
                    .as_ref()
                    .map(|notice| super::draw::row_notice(notice, tokens)),
            )
            .child(inspected_run(page, inspection, tokens, touch))
            .into_any_element();
    }
    match page.body {
        Body::Loading => div()
            .flex()
            .items_center()
            .justify_center()
            .p(px(spacing::S6))
            .child(kit::loading::activity_indicator(
                "history-loading",
                kit::loading::Size::Large,
                tokens.neutral.foreground_muted,
            ))
            .into_any_element(),
        Body::Empty => div()
            .type_(Type::Body)
            .text_color(tokens.neutral.foreground_muted)
            .whitespace_normal()
            .child(shell.words.schedules().history_empty())
            .into_any_element(),
        Body::Failed => div()
            .children(
                page.notice
                    .as_ref()
                    .map(|notice| super::draw::row_notice(notice, tokens)),
            )
            .into_any_element(),
        Body::Content => {
            let mut card = kit::settings::card(tokens);
            for (index, run) in page.runs.iter().enumerate() {
                let open = open_button(shell, page.visit, run, tokens, touch, cx);
                let inspect = inspect_button(page.visit, run, tokens, touch, cx);
                card = card.child(row(
                    run,
                    open.into_iter().chain([inspect]),
                    index == 0,
                    tokens,
                    touch,
                ));
            }
            div()
                .flex()
                .flex_col()
                .gap(px(spacing::S3))
                .children(
                    page.notice
                        .as_ref()
                        .map(|notice| super::draw::row_notice(notice, tokens)),
                )
                .children(
                    shell
                        .areas
                        .schedules
                        .ui
                        .history_open_failure
                        .map(|failure| {
                            super::draw::row_notice(
                                &Notice {
                                    label: shell.session_navigation_words(failure).into(),
                                    variant: vessel_app_view::alert::Variant::Error,
                                },
                                tokens,
                            )
                        }),
                )
                .child(card)
                .into_any_element()
        }
    }
}
fn row(
    run: &Run,
    actions: impl IntoIterator<Item = AnyElement>,
    first: bool,
    tokens: &Tokens,
    touch: bool,
) -> Div {
    let content = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(spacing::S1))
        .child(
            div()
                .type_(Type::Body)
                .whitespace_normal()
                .child(SharedString::from(Arc::clone(&run.heading))),
        )
        .children(run.session_label.as_ref().map(|session| {
            div()
                .type_(Type::Meta)
                .whitespace_normal()
                .child(SharedString::from(Arc::clone(session)))
        }))
        .children(run.reason.as_ref().map(|reason| {
            div()
                .type_(Type::Meta)
                .text_color(tokens.neutral.foreground_muted)
                .whitespace_normal()
                .child(SharedString::from(Arc::clone(reason)))
        }));
    let badge = kit::badge::badge(
        SharedString::from(Arc::clone(&run.outcome)),
        crate::badge::variant(run.variant),
        kit::badge::Size::ExtraSmall,
        None,
        tokens,
    );
    kit::settings::row_with_content(
        content.into_any_element(),
        Some(
            div()
                .flex()
                .items_center()
                .flex_wrap()
                .gap(px(spacing::S2))
                .child(badge)
                .children(actions)
                .into_any_element(),
        ),
        first,
        touch,
        tokens,
    )
}

fn inspected_run(page: &Page, inspection: &Inspection, tokens: &Tokens, touch: bool) -> Div {
    match inspection {
        Inspection::Run(detail) => {
            let selected = page.runs.iter().find(|run| run.number == detail.number);
            kit::settings::card(tokens)
                .children(selected.map(|run| row(run, None, true, tokens, touch)))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(spacing::S1))
                        .p(px(spacing::S3))
                        .type_(Type::Body)
                        .whitespace_normal()
                        .child(SharedString::from(Arc::clone(&detail.due)))
                        .child(SharedString::from(Arc::clone(&detail.trigger))),
                )
                .children(detail.output.as_ref().map(|(label, output)| {
                    div()
                        .debug_selector(|| "history-run-output".to_owned())
                        .flex()
                        .flex_col()
                        .gap(px(spacing::S1))
                        .p(px(spacing::S3))
                        .type_(Type::Body)
                        .whitespace_normal()
                        .child(SharedString::from(Arc::clone(label)))
                        .children(
                            output
                                .as_str()
                                .lines()
                                .map(|line| SharedString::from(line.to_owned())),
                        )
                }))
        }
        Inspection::Missing(label) => div()
            .type_(Type::Body)
            .whitespace_normal()
            .child(SharedString::from(Arc::clone(label))),
    }
}

fn inspect_button(
    visit: Visit,
    run: &Run,
    tokens: &Tokens,
    touch: bool,
    cx: &mut Context<'_, Shell>,
) -> AnyElement {
    let number = run.number;
    kit::button_with_kind_at(
        ("history-inspect-run", number.get()),
        SharedString::from(Arc::clone(&run.inspect_label)),
        ButtonKind::Ghost,
        ButtonState::Enabled,
        ControlSizing::from_compact(touch),
        tokens,
    )
    .debug_selector(|| format!("history-inspect-run-{}", number.get()))
    .on_click(cx.listener(move |shell, _, _, cx| inspect(shell, visit, number, cx)))
    .into_any_element()
}

fn open_button(
    shell: &Shell,
    visit: Visit,
    run: &Run,
    tokens: &Tokens,
    touch: bool,
    cx: &mut Context<'_, Shell>,
) -> Option<AnyElement> {
    let _link = run.link.as_ref()?;
    let number = run.number;
    let pending = shell.areas.schedules.ui.history_open.is_some();
    let mut button = kit::button_with_kind_at(
        ("history-open-session", number.get()),
        shell.words.schedules().history_open_chat(),
        ButtonKind::Outline,
        if pending {
            ButtonState::Disabled
        } else {
            ButtonState::Enabled
        },
        ControlSizing::from_compact(touch),
        tokens,
    );
    if !pending {
        button = button.on_click(cx.listener(move |shell, _, _, cx| {
            open_run_session(shell, visit, number, cx);
        }));
    }
    Some(button.into_any_element())
}

fn open_run_session(
    shell: &mut Shell,
    visit: Visit,
    number: RunNumber,
    cx: &mut Context<'_, Shell>,
) {
    if shell.route != crate::routes::Route::Schedules
        || shell.areas.schedules.ui.history != Some(visit)
        || shell.areas.schedules.ui.history_open.is_some()
    {
        return;
    }
    let reader = &shell.areas.schedules.data.history;
    let Some(link) = reader.session_link(visit, number) else {
        return;
    };
    let lookup = shell.open_session_on_connection(link.connection().clone(), link.session(), cx);
    let ui = &mut shell.areas.schedules.ui;
    ui.history_open_failure = lookup.is_none().then_some(Failure::Busy);
    ui.history_open = lookup;
}

impl Shell {
    pub(crate) fn stop_history_navigation(&mut self) {
        if let Some((ticket, cancel)) = self.areas.schedules.ui.history_open.take() {
            self.cancel_session_navigation_request(ticket);
            drop(cancel);
        }
    }

    /// Keep scoped lookup failures inside the visit that owns the action.
    pub(crate) fn history_navigation_failed(
        &mut self,
        ticket: NavigationTicket,
        failure: Failure,
    ) -> bool {
        let ui = &mut self.areas.schedules.ui;
        if ui
            .history_open
            .as_ref()
            .is_none_or(|(pending, _)| *pending != ticket)
        {
            return false;
        }
        ui.history_open = None;
        ui.history_open_failure = Some(failure);
        true
    }
}

#[cfg(test)]
mod tests;
