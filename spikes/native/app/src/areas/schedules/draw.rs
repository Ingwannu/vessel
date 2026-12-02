//! `SchedulesScreen` frames and cached body states. Shared controls draw every
//! surface; no formatting, system lookup or node call runs during painting.
use crate::shell::Shell;
use std::sync::Arc;
use vessel_app_kit::{
    self as kit, ButtonKind, ButtonState, ControlSizing, Tokens, Type, TypeExt as _,
    theme::spacing,
    ui::{
        AnyElement, Context, Div, InteractiveElement as _, IntoElement as _, ParentElement as _,
        SharedString, StatefulInteractiveElement as _, Styled as _, Window, div, px,
    },
};
use vessel_app_view::schedules::{locale, page::Body, presentation::Notice};
const EMPTY_MAX_WIDTH: f32 = 420.0;
fn inset(touch: bool) -> kit::ui::Pixels {
    px(if touch { spacing::S3 } else { spacing::S6 })
}
fn centered() -> Div {
    div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(spacing::S6))
        .p(px(spacing::S6))
}
pub(crate) fn render(
    shell: &Shell,
    tokens: &Tokens,
    window: &mut Window,
    cx: &mut Context<'_, Shell>,
) -> AnyElement {
    if !shell.areas.schedules.ui.pending_focus.is_empty() {
        cx.defer_in(window, Shell::schedules_overlay_frame);
    }
    let touch = kit::breakpoint::phone(window);
    if shell.areas.schedules.editor.frame_pending() {
        cx.defer_in(window, Shell::schedule_form_frame);
    }
    let title = shell.words.sidebar().schedules();
    let header = if touch {
        let owner = cx.entity().downgrade();
        kit::compact_header(
            title,
            Vec::new(),
            move |window, cx| {
                let _closed = owner.update(cx, |shell, cx| shell.toggle_sidebar(window, cx));
            },
            tokens,
        )
    } else {
        kit::screen_header(title, Vec::new(), tokens, false)
    };
    let mut root = div()
        .relative()
        .size_full()
        .min_w_0()
        .flex()
        .flex_col()
        .bg(tokens.neutral.surface0)
        .text_color(tokens.neutral.foreground)
        .child(header);
    if shell.areas.schedules.data.page.filters_visible() {
        root = root.child(
            div()
                .px(inset(touch))
                .pt(px(spacing::S4))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(spacing::S3))
                .child(
                    super::filters::toolbar(shell, tokens, touch, cx)
                        .min_w_0()
                        .flex_shrink_1(),
                )
                .child(super::editor::new_button(
                    "schedules-new",
                    shell,
                    tokens,
                    touch,
                    cx,
                )),
        );
    }
    root = root.child(body(shell, tokens, touch, cx));
    if let Some(popup) = super::filters::popup(shell, tokens, window, cx) {
        root = root.child(popup);
    }
    if let Some(menu) = super::overlays::menu(shell, tokens, touch, cx) {
        root = root.child(menu);
    }
    if let Some(dialog) = super::overlays::deletion(shell, tokens, window, touch, cx) {
        root = root.child(dialog);
    }
    root.children(super::editor::render(shell, tokens, window, touch, cx))
        .children(super::history::render(shell, tokens, window, touch, cx))
        .into_any_element()
}
fn body(shell: &Shell, tokens: &Tokens, touch: bool, cx: &mut Context<'_, Shell>) -> AnyElement {
    let data = &shell.areas.schedules.data;
    match data.body {
        Body::Loading => centered()
            .child(kit::loading::activity_indicator(
                "schedules-loading",
                kit::loading::Size::Large,
                tokens.neutral.foreground_muted,
            ))
            .into_any_element(),
        Body::Failed => failed(shell, tokens, touch, cx),
        Body::Empty if !data.page.filters_visible() => centered()
            .children(host_errors(shell, tokens, touch, cx))
            .child(empty(shell, tokens, touch, cx))
            .into_any_element(),
        Body::Empty | Body::Content => content(shell, tokens, touch, cx),
    }
}
fn failed(shell: &Shell, tokens: &Tokens, touch: bool, cx: &mut Context<'_, Shell>) -> AnyElement {
    let data = &shell.areas.schedules.data;
    let mut body = centered();
    if let Some(local) = &data.local {
        body = body.child(notice(local, tokens));
    } else if data.blocking.is_empty() {
        body = body.child(
            div()
                .type_(Type::Body)
                .text_color(tokens.neutral.foreground_muted)
                .text_center()
                .whitespace_normal()
                .child(shell.words.schedules().unable()),
        );
    } else {
        for message in &data.blocking {
            body = body.child(notice(message, tokens));
        }
    }
    body.children(retry_button(shell, tokens, touch, cx))
        .into_any_element()
}

fn retry_button(
    shell: &Shell,
    tokens: &Tokens,
    touch: bool,
    cx: &mut Context<'_, Shell>,
) -> Option<AnyElement> {
    shell.areas.schedules.data.page.retry_available().then(|| {
        kit::button_with_kind_at(
            "schedules-retry",
            shell.words.schedules().retry(),
            ButtonKind::Ghost,
            ButtonState::Enabled,
            ControlSizing::from_compact(touch),
            tokens,
        )
        .debug_selector(|| "schedules-retry".to_owned())
        .on_click(cx.listener(|shell, _, _, cx| {
            shell.areas.schedules.data.page.retry_failed();
            shell.schedules_due();
            let _changed = shell.schedules_changed(cx);
            cx.notify();
        }))
        .into_any_element()
    })
}
fn content(shell: &Shell, tokens: &Tokens, touch: bool, cx: &mut Context<'_, Shell>) -> AnyElement {
    let data = &shell.areas.schedules.data;
    let mut content = div()
        .flex()
        .flex_col()
        .w_full()
        .flex_grow(1.0)
        .gap(px(spacing::S3))
        .pt(px(spacing::S4))
        .pb(px(spacing::S6));
    if let Some(errors) = host_errors(shell, tokens, touch, cx) {
        content = content.child(div().px(inset(touch)).child(errors));
    }
    if let Some(local) = &data.local {
        content = content.child(div().px(inset(touch)).child(notice(local, tokens)));
    }
    if data.body == Body::Content {
        let mut card = kit::settings::card(tokens);
        for (index, row) in data.rows.iter().enumerate() {
            card = card.child(super::row::render(shell, row, index, tokens, touch, cx));
        }
        content = content.child(div().px(inset(touch)).child(card));
    } else {
        content = content.child(centered().child(empty(shell, tokens, touch, cx)));
    }
    div()
        .id("schedules-scroll")
        .min_h_0()
        .flex_1()
        .flex()
        .flex_col()
        .overflow_y_scroll()
        .child(content)
        .into_any_element()
}
pub(super) fn notice(message: &Notice, tokens: &Tokens) -> Div {
    kit::alert::alert(
        kit::alert::Content {
            title: None,
            description: Some(
                div()
                    .child(SharedString::from(Arc::clone(&message.label)))
                    .into_any_element(),
            ),
            action: None,
        },
        crate::badge::alert_variant(message.variant),
        kit::alert::Size::ExtraSmall,
        tokens,
    )
}
fn empty(shell: &Shell, tokens: &Tokens, touch: bool, cx: &mut Context<'_, Shell>) -> Div {
    let bucket = shell.areas.schedules.data.page.bucket;
    let hint = locale::empty_hint(bucket, shell.words);
    let mut words = div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(spacing::S2))
        .child(
            div()
                .type_(Type::Body)
                .text_center()
                .whitespace_normal()
                .child(locale::empty_title(bucket, shell.words)),
        );
    if let Some(hint) = hint {
        words = words.child(
            div()
                .type_(Type::Body)
                .text_color(tokens.neutral.foreground_muted)
                .text_center()
                .whitespace_normal()
                .child(hint),
        );
    }
    div()
        .w_full()
        .max_w(px(EMPTY_MAX_WIDTH))
        .flex()
        .flex_col()
        .items_center()
        .gap(px(if hint.is_some() {
            spacing::S4
        } else {
            spacing::S3
        }))
        .child(kit::picker::glyph(
            kit::assets::Glyph::CalendarClock,
            kit::theme::icon::LG,
            tokens.neutral.foreground_muted,
        ))
        .child(words)
        .children(
            (bucket == vessel_app_view::schedules::Bucket::Active).then(|| {
                super::editor::new_button("schedules-empty-new", shell, tokens, touch, cx)
            }),
        )
}

pub(super) fn row_notice(message: &Notice, tokens: &Tokens) -> Div {
    div().mt(px(spacing::S3)).child(notice(message, tokens))
}

fn host_errors(
    shell: &Shell,
    tokens: &Tokens,
    touch: bool,
    cx: &mut Context<'_, Shell>,
) -> Option<Div> {
    let lines = &shell.areas.schedules.data.host_errors;
    if lines.is_empty() {
        return None;
    }
    Some(kit::alert::alert(
        kit::alert::Content {
            title: None,
            description: Some(
                div()
                    .children(lines.iter().cloned().map(|line| div().child(line)))
                    .into_any_element(),
            ),
            action: retry_button(shell, tokens, touch, cx),
        },
        kit::alert::Variant::Warning,
        kit::alert::Size::ExtraSmall,
        tokens,
    ))
}
