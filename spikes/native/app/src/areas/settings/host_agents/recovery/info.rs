//! The same recovery explanation opens by click or tap through the kit.

use std::rc::Rc;

use vessel_app_kit::assets::Glyph;
use vessel_app_kit::picker::anchor_probe;
use vessel_app_kit::popover::{
    self, Alignment, Dismissal, Lease, PopoverContent, PopoverHandlers, PopoverState, Width,
};
use vessel_app_kit::theme::spacing;
use vessel_app_kit::tooltip::Place;
use vessel_app_kit::ui::{
    AnyElement, Context, FluentBuilder as _, InteractiveElement as _, IntoElement as _,
    ParentElement as _, StatefulInteractiveElement as _, Styled as _, Window, div, px,
};
use vessel_app_kit::{Tokens, Type, TypeExt as _, glyph};
use vessel_app_view::connection::ConnectionContext;

use super::Shell;
use crate::areas::settings::host_agents::{Open, TIP_PULL};

/// The reference limits this explanatory text to a 280-point column.
const WIDTH: u16 = 280;

pub(super) struct Tip {
    place: Place,
    popover: PopoverState,
    lease: Option<Lease>,
}

impl Tip {
    pub(super) fn new(cx: &mut Context<'_, Shell>) -> Self {
        Self {
            place: Place::default(),
            popover: PopoverState::new(cx),
            lease: None,
        }
    }

    pub(super) const fn is_open(&self) -> bool {
        self.popover.is_open()
    }

    pub(super) fn dismiss(&mut self, window: &mut Window, cx: &mut Context<'_, Shell>) {
        if let Some(lease) = self.lease.take() {
            let _closed = self.popover.close(&lease, window, cx);
        }
    }
}

impl Shell {
    fn recovery_info(
        &mut self,
        drawn: &ConnectionContext,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        if self.host_agents_context().as_ref() != Some(drawn) {
            return;
        }
        let state = &mut self.areas.settings.host_agents;
        if state.recovery.edit.is_some() {
            return;
        }
        let tip = &mut state.recovery.info;
        if tip.is_open() {
            tip.dismiss(window, cx);
        } else if let Some(anchor) = tip.place.get() {
            tip.lease = Some(tip.popover.open(anchor, Alignment::Start, window, cx));
        }
        cx.notify();
    }
}

pub(super) fn title(
    shell: &Shell,
    open: &Open,
    tokens: &Tokens,
    compact: bool,
    cx: &mut Context<'_, Shell>,
) -> AnyElement {
    let words = shell.words.restart_recovery();
    let state = &shell.areas.settings.host_agents;
    let info = &state.recovery.info;
    let context = open.context.clone();
    let trigger = div()
        .id("settings-restart-recovery-info")
        .debug_selector(|| "settings-restart-recovery-info".to_owned())
        .focusable()
        .tab_stop(true)
        .role(gpui::Role::Button)
        .aria_label(words.about())
        .cursor_pointer()
        .p(px(spacing::S1))
        .ml(px(TIP_PULL))
        .when(compact, |trigger| {
            trigger
                .flex()
                .items_center()
                .justify_center()
                .size(px(spacing::S12))
        })
        .child(glyph(
            Glyph::Info,
            vessel_app_kit::theme::icon::MD,
            tokens.neutral.foreground_muted,
        ))
        .on_click(
            cx.listener(move |shell, _, window, cx| shell.recovery_info(&context, window, cx)),
        );
    let trigger = if compact || info.is_open() {
        trigger.child(anchor_probe(&info.place))
    } else {
        state.tips.on(trigger, &info.place, words.info(), compact)
    };
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(spacing::S2))
        .child(
            div()
                .type_(Type::Body)
                .text_color(tokens.neutral.foreground)
                .child(words.title()),
        )
        .child(trigger)
        .into_any_element()
}

pub(super) fn popover(
    shell: &Shell,
    tokens: &Tokens,
    window: &Window,
    cx: &mut Context<'_, Shell>,
) -> Option<AnyElement> {
    let tip = &shell.areas.settings.host_agents.recovery.info;
    let words = shell.words.restart_recovery();
    let handlers = PopoverHandlers {
        state: |shell: &mut Shell| &mut shell.areas.settings.host_agents.recovery.info.popover,
        admit: Rc::new(|shell: &mut Shell, _, _, _| {
            shell.areas.settings.host_agents.recovery.info.lease = None;
            Dismissal::Close
        }),
    };
    popover::popover(
        &tip.popover,
        PopoverContent::new(
            "restart-recovery-info-popover",
            words.title(),
            div()
                .type_(Type::Body)
                .child(words.info())
                .into_any_element(),
            Width::new(WIDTH)?,
        ),
        &handlers,
        tokens,
        window,
        vessel_app_kit::breakpoint::phone(window),
        cx,
    )
}
