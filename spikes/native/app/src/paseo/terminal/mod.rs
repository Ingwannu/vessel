//! The Paseo shell's terminal page. The workspace selection comes from the
//! root, while a runtime task owns the terminal parser and the daemon slot.

mod input;
mod surface;
mod worker;

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{AnyView, App, AppContext as _, FocusHandle, Subscription, Task, Window};
use vessel_app_kit::terminal_grid::GridFrame;
use vessel_app_kit::theme::spacing::{S2, S3};
use vessel_app_kit::ui::{
    AnyElement, Bounds, Context, FluentBuilder as _, IntoElement, ParentElement as _, Pixels,
    Render, StatefulInteractiveElement as _, Styled as _, div, px,
};
use vessel_app_kit::{
    ButtonKind, ButtonState, DialogContent, DialogSize, DialogState, Scheme, Tokens, Type,
    TypeExt as _, breakpoint, button_with_kind, dialog, tokens,
};
use vessel_app_link::paseo::terminals::{TerminalId, Workspace};
use vessel_app_view::terminal::Focus;

use crate::areas::terminal::scroll::Wheel;

use super::{PageContext, Selection};
use worker::{Action, Controls, Screen, Stage, State, Surface};

/// Mount in the current host's shell. A host switch drops this page and its subscriptions.
pub(super) fn mount(page: &PageContext, window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| Page::new(page, window, cx)).into()
}

struct Page {
    workspace: Option<Workspace>,
    controls: Controls,
    state: State,
    focus: FocusHandle,
    focus_next: bool,
    surface: Surface,
    settling: Option<Task<()>>,
    probe: Rc<Cell<Option<Bounds<Pixels>>>>,
    wheel: Wheel,
    confirm: Option<TerminalId>,
    dialog: DialogState,
    cached: Option<(Arc<Screen>, Scheme, Rc<GridFrame>)>,
    preedit: Option<String>,
    local_error: Option<&'static str>,
    _selection: Subscription,
    _focus_in: Subscription,
    _focus_out: Subscription,
    _updates: Task<()>,
}

impl Page {
    fn new(page: &PageContext, window: &mut Window, cx: &mut Context<'_, Self>) -> Self {
        let workspace = workspace_of(page.selection.read(cx));
        let controls = Controls::start(page.client.clone(), &page.runtime, workspace.clone());
        let mut state = controls.state.clone();
        let updates = cx.spawn(async move |this, cx| {
            while state.changed().await.is_ok() {
                let current = state.borrow_and_update().clone();
                if this
                    .update(cx, |view, cx| view.receive(current, cx))
                    .is_err()
                {
                    return;
                }
            }
        });
        let selection = cx.observe(&page.selection, |view, selection, cx| {
            let workspace = workspace_of(selection.read(cx));
            if view.workspace != workspace {
                view.workspace.clone_from(&workspace);
                view.focus_next = false;
                view.confirm = None;
                view.preedit = None;
                view.cached = None;
                view.local_error = None;
                view.wheel = Wheel::default();
                drop(view.controls.workspace.send_replace(workspace));
                cx.notify();
            }
        });
        let focus = cx.focus_handle();
        let focus_in = cx.on_focus_in(&focus, window, |view, _, _| view.set_focus(Focus::Held));
        let focus_out =
            cx.on_focus_out(&focus, window, |view, _, _, _| view.set_focus(Focus::Lost));
        Self {
            workspace,
            controls,
            state: State::default(),
            focus,
            focus_next: false,
            surface: Surface::default(),
            settling: None,
            probe: Rc::default(),
            wheel: Wheel::default(),
            confirm: None,
            dialog: DialogState::new(cx),
            cached: None,
            preedit: None,
            local_error: None,
            _selection: selection,
            _focus_in: focus_in,
            _focus_out: focus_out,
            _updates: updates,
        }
    }

    fn receive(&mut self, current: State, cx: &mut Context<'_, Self>) {
        if current.workspace != self.workspace {
            return;
        }
        if self.state.selected != current.selected {
            self.preedit = None;
            self.wheel = Wheel::default();
        }
        self.state = current;
        cx.notify();
    }

    fn action(&mut self, action: Action, cx: &mut Context<'_, Self>) -> bool {
        if self.state.workspace == self.workspace && self.controls.submit(&self.state, action) {
            self.local_error = None;
            true
        } else {
            self.local_error = Some("Terminal is busy");
            cx.notify();
            false
        }
    }

    fn create(&mut self, cx: &mut Context<'_, Self>) {
        if let Some(workspace) = self.workspace.clone()
            && self.action(Action::Create(workspace), cx)
        {
            self.focus_next = true;
            // The worker's next state replaces this provisional busy state.
            self.state.stage = Stage::Creating;
            cx.notify();
        }
    }

    fn select(&mut self, id: TerminalId, cx: &mut Context<'_, Self>) {
        if self.action(Action::Open(id), cx) {
            self.focus_next = true;
            cx.notify();
        }
    }

    fn ask_close(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        self.confirm.clone_from(&self.state.selected);
        if self.confirm.is_some() {
            self.dialog.focus(window, cx);
            cx.notify();
        }
    }

    fn dismiss(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        self.confirm = None;
        self.dialog.dismissed(window, cx);
        cx.notify();
    }

    fn confirm_close(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        if let Some(id) = self.confirm.clone() {
            let _accepted = self.action(Action::Close(id), cx);
        }
        self.dismiss(window, cx);
    }

    fn close_prompt(
        &self,
        window: &mut Window,
        tokens: &Tokens,
        cx: &mut Context<'_, Self>,
    ) -> Option<AnyElement> {
        let _terminal = self.confirm.as_ref()?;
        let footer = vec![
            button_with_kind(
                "paseo-terminal-cancel",
                "Cancel",
                ButtonKind::Secondary,
                ButtonState::Enabled,
                tokens,
            )
            .on_click(cx.listener(|view, _, window, cx| view.dismiss(window, cx)))
            .into_any_element(),
            button_with_kind(
                "paseo-terminal-confirm-close",
                "Close",
                ButtonKind::Destructive,
                ButtonState::Enabled,
                tokens,
            )
            .on_click(cx.listener(|view, _, window, cx| view.confirm_close(window, cx)))
            .into_any_element(),
        ];
        let narrow = breakpoint::phone(window);
        Some(dialog(
            &self.dialog,
            DialogContent {
                title: "Close terminal?".into(),
                body: div()
                    .child("Any running process in this terminal will be stopped immediately.")
                    .into_any_element(),
                footer,
                size: DialogSize::Normal,
            },
            tokens,
            window,
            narrow,
            Self::dismiss,
            cx,
        ))
    }

    fn toolbar(&self, ready: bool, tokens: &Tokens, cx: &Context<'_, Self>) -> AnyElement {
        let choices = self
            .state
            .terminals
            .iter()
            .enumerate()
            .filter(|_| ready)
            .map(|(index, terminal)| {
                let id = terminal.id().clone();
                let kind = if self.state.selected.as_ref() == Some(&id) {
                    ButtonKind::Primary
                } else {
                    ButtonKind::Secondary
                };
                button_with_kind(
                    ("paseo-terminal", index),
                    terminal.label().to_owned(),
                    kind,
                    ButtonState::Enabled,
                    tokens,
                )
                .on_click(cx.listener(move |view, _, _, cx| view.select(id.clone(), cx)))
                .into_any_element()
            });
        let can_create = ready
            && self.workspace.is_some()
            && !matches!(
                self.state.stage,
                Stage::Offline | Stage::Loading | Stage::Creating | Stage::Attaching
            );
        let can_close = ready
            && self.state.selected.is_some()
            && !matches!(
                self.state.stage,
                Stage::Offline | Stage::Loading | Stage::Creating
            );
        div()
            .flex()
            .items_center()
            .flex_wrap()
            .gap(px(S2))
            .px(px(S3))
            .py(px(S2))
            .child(
                button_with_kind(
                    "paseo-terminal-new",
                    "New terminal",
                    ButtonKind::Primary,
                    enabled(can_create),
                    tokens,
                )
                .on_click(cx.listener(|view, _, _, cx| view.create(cx))),
            )
            .children(choices)
            .when(can_close, |bar| {
                bar.child(
                    button_with_kind(
                        "paseo-terminal-close",
                        "Close terminal",
                        ButtonKind::Secondary,
                        ButtonState::Enabled,
                        tokens,
                    )
                    .on_click(cx.listener(|view, _, window, cx| view.ask_close(window, cx))),
                )
            })
            .into_any_element()
    }

    fn status(&self, ready: bool) -> Option<&'static str> {
        if self.workspace.is_none() {
            return Some("Select a workspace to use its terminals.");
        }
        if !ready {
            return Some("Loading terminals…");
        }
        match self.state.stage {
            Stage::Offline => Some("Host is not connected"),
            Stage::Loading => Some("Loading terminals…"),
            Stage::Idle => Some("Open or create a terminal"),
            Stage::Creating => Some("Creating terminal…"),
            Stage::Attaching => Some("Attaching to terminal…"),
            Stage::Exited => Some("Terminal exited"),
            Stage::Live | Stage::Failed => None,
        }
    }
}

impl Render for Page {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let tokens = tokens(cx);
        let ready = self.state.workspace == self.workspace;
        let toolbar = self.toolbar(ready, &tokens, cx);
        let pane =
            (ready && self.state.selected.is_some()).then(|| self.terminal(window, &tokens, cx));
        let status = self.status(ready);
        let error = ready
            .then_some(self.local_error.or(self.state.error))
            .flatten();
        div()
            .size_full()
            .min_h_0()
            .flex()
            .flex_col()
            .relative()
            .child(toolbar)
            .children(pane)
            .children(status.map(|text| {
                div()
                    .px(px(S3))
                    .py(px(S2))
                    .type_(Type::Meta)
                    .text_color(tokens.neutral.foreground_muted)
                    .child(text)
            }))
            .children(error.map(|text| {
                div()
                    .px(px(S3))
                    .py(px(S2))
                    .type_(Type::Meta)
                    .text_color(tokens.neutral.destructive)
                    .child(text)
            }))
            .children(self.close_prompt(window, &tokens, cx))
    }
}

fn workspace_of(selection: &Selection) -> Option<Workspace> {
    Workspace::new(
        selection.workspace_id.clone()?,
        selection.workspace_cwd.clone()?,
    )
}

const fn enabled(active: bool) -> ButtonState {
    if active {
        ButtonState::Enabled
    } else {
        ButtonState::Disabled
    }
}
