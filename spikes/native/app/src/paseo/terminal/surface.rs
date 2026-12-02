//! Render the runtime snapshot with the existing native grid and measure
//! its real canvas, so PTY resizing follows the focus owner.

use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use gpui::{ElementInputHandler, KeyDownEvent, ScrollEvent};
use vessel_app_kit::picker::anchor_probe;
use vessel_app_kit::terminal_grid::{CellSize, GridCursor, GridFrame, cell_size, terminal_grid};
use vessel_app_kit::ui::{
    AnyElement, Bounds, Context, InteractiveElement as _, IntoElement as _, MouseButton,
    ParentElement as _, Pixels, StatefulInteractiveElement as _, Styled as _, Window, canvas, div,
    point, px, size,
};
use vessel_app_kit::{Tokens, Type, TypeExt as _};
use vessel_app_view::terminal::paint::rows;
use vessel_app_view::terminal::{Focus, GridSize};

use crate::areas::terminal::scroll::Step;
use crate::areas::terminal::{convert, font_size};

use super::Page;
use super::worker::{Action, ScrollStep, Stage};

const SETTLE: Duration = Duration::from_millis(100);

impl Page {
    pub(super) fn terminal(
        &mut self,
        window: &mut Window,
        tokens: &Tokens,
        cx: &mut Context<'_, Self>,
    ) -> AnyElement {
        let cell = cell_size(window, font_size());
        cx.on_next_frame(window, move |view, window, cx| {
            if view.focus_next && view.state.stage == Stage::Live {
                view.focus_next = false;
                view.focus.focus(window, cx);
            }
            view.measure(cell, cx);
        });
        let frame = self.frame(tokens);
        let palette = convert::palette(&tokens.terminal);
        let entity = cx.entity();
        let focus = self.focus.clone();
        let input = canvas(
            |_, _, _| {},
            move |bounds, (), window, cx| {
                window.handle_input(&focus, ElementInputHandler::new(bounds, entity), cx);
            },
        )
        .absolute()
        .size_full();
        div()
            .id("paseo-terminal-surface")
            .role(gpui::Role::TextInput)
            .aria_label("Terminal input")
            .track_focus(&self.focus)
            .flex_1()
            .min_h_0()
            .relative()
            .overflow_hidden()
            .bg(convert::hsla(palette.background))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|view, _, window, cx| view.focus.focus(window, cx)),
            )
            .on_key_down(cx.listener(|view, event: &KeyDownEvent, _, cx| view.key(event, cx)))
            .on_scroll(
                cx.listener(move |view, event: &ScrollEvent, _, cx| view.scroll(event, cell, cx)),
            )
            .children(frame.map(|frame| terminal_grid(frame, cell)))
            .child(anchor_probe(&self.probe))
            .child(input)
            .children(self.marked(cell, tokens))
            .into_any_element()
    }

    fn frame(&mut self, tokens: &Tokens) -> Option<Rc<GridFrame>> {
        let screen = self.state.screen.as_ref()?;
        if let Some((cached, scheme, frame)) = &self.cached
            && Arc::ptr_eq(cached, screen)
            && *scheme == tokens.scheme
        {
            return Some(Rc::clone(frame));
        }
        let palette = convert::palette(&tokens.terminal);
        let cursor = screen.grid.cursor.map(|cell| GridCursor {
            row: cell.row,
            col: cell.col,
            color: convert::hsla(palette.cursor),
        });
        let frame = Rc::new(GridFrame {
            rows: rows(&screen.grid, &palette)
                .iter()
                .map(convert::row)
                .collect(),
            cursor,
            background: convert::hsla(palette.background),
            font_size: font_size(),
        });
        self.cached = Some((Arc::clone(screen), tokens.scheme, Rc::clone(&frame)));
        Some(frame)
    }

    fn measure(&mut self, cell: CellSize, cx: &mut Context<'_, Self>) {
        let Some(bounds) = self.probe.get() else {
            return;
        };
        let (cols, rows) = cell.fit(bounds.size);
        let fit = GridSize::within(cols, rows).ok();
        if self.surface.size == fit {
            return;
        }
        self.surface.size = fit;
        // Continuous drags only send the last fit, while focus claims are immediate.
        self.settling = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SETTLE).await;
            drop(this.update(cx, |view, _| view.publish_surface()));
        }));
    }

    pub(super) fn set_focus(&mut self, focus: Focus) {
        self.surface.focus = focus;
        self.publish_surface();
    }

    fn publish_surface(&self) {
        let _previous = self.controls.surface.send_replace(self.surface);
    }

    fn scroll(&mut self, event: &ScrollEvent, cell: CellSize, cx: &mut Context<'_, Self>) {
        if self.state.stage != Stage::Live {
            return;
        }
        let Some(terminal) = self.state.selected.clone() else {
            return;
        };
        let Some(step) = self
            .wheel
            .step(event.delta.pixel_delta(cell.height).y, cell)
        else {
            return;
        };
        let step = match step {
            Step::Earlier(lines) => ScrollStep::Earlier(lines),
            Step::Later(lines) => ScrollStep::Later(lines),
        };
        if self.action(Action::Scroll { terminal, step }, cx) {
            cx.stop_propagation();
        }
    }

    fn marked(&self, cell: CellSize, tokens: &Tokens) -> Option<AnyElement> {
        let text = self.preedit.as_ref()?;
        let at = self.cursor_bounds(
            Bounds {
                origin: point(Pixels::ZERO, Pixels::ZERO),
                size: size(Pixels::ZERO, Pixels::ZERO),
            },
            cell,
        )?;
        let palette = convert::palette(&tokens.terminal);
        Some(
            div()
                .absolute()
                .top(at.origin.y)
                .left(at.origin.x)
                .h(at.size.height)
                .underline()
                .type_(Type::Body)
                .text_size(font_size())
                .text_color(convert::hsla(palette.foreground))
                .bg(convert::hsla(palette.background))
                .child(text.clone())
                .into_any_element(),
        )
    }

    pub(super) fn cursor_bounds(
        &self,
        outer: Bounds<Pixels>,
        cell: CellSize,
    ) -> Option<Bounds<Pixels>> {
        let cursor = self.state.screen.as_ref()?.grid.cursor?;
        let along = |origin: Pixels, stride: Pixels, count: u16| {
            px(f32::from(stride).mul_add(f32::from(count), f32::from(origin)))
        };
        Some(Bounds {
            origin: point(
                along(outer.origin.x, cell.width, cursor.col),
                along(outer.origin.y, cell.height, cursor.row),
            ),
            size: size(cell.width, cell.height),
        })
    }
}
