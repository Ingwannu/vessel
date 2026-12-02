//! Settings › Terminals edits the node's terminal hook policy on its own lease.
//! The setting is independent of profiles so an edit never replaces the list.
use vessel_app_kit::settings::{self, switch};
use vessel_app_kit::theme::spacing::S4;
use vessel_app_kit::ui::{
    AnyElement, Context, Div, IntoElement as _, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, div, px,
};
use vessel_app_kit::{Tokens, Type, TypeExt as _, outline_button};
use vessel_app_link::Command;
use vessel_app_link::node_settings::{Ask, Request, TerminalHooks};
use vessel_app_view::Reach;
use vessel_app_view::connection::ConnectionContext;
use vessel_app_view::devices::Ticket;
use vessel_app_view::idle_release::Problem;
use vessel_app_view::settings::Section;

use crate::{routes::Route, shell::Shell};

pub(super) struct Open {
    context: ConnectionContext,
    pending: Option<Ticket>,
    confirmed: Option<TerminalHooks>,
    refused: Option<Problem>,
}

impl Shell {
    pub(super) fn settle_terminal_hooks(&mut self, shown: bool) {
        let context = shown.then(|| hooks_context(self)).flatten();
        let state = &mut self.areas.terminal_profiles;
        if state.hooks.as_ref().map(|open| &open.context) == context.as_ref() {
            return;
        }
        state.hooks = context.map(|context| Open {
            context,
            pending: None,
            confirmed: None,
            refused: None,
        });
        self.request_terminal_hooks(Request::TerminalHooks(None));
    }

    fn request_terminal_hooks(&mut self, request: Request) {
        let context = hooks_context(self);
        let state = &mut self.areas.terminal_profiles;
        let Some(open) = state
            .hooks
            .as_mut()
            .filter(|open| context.as_ref() == Some(&open.context) && open.pending.is_none())
        else {
            return;
        };
        let Ok(ticket) = state.tickets.next_ticket() else {
            return;
        };
        open.pending = Some(ticket);
        open.refused = None;
        let ask = Ask {
            context: open.context.clone(),
            ticket,
            request,
        };
        self.command(Command::NodeSettings(ask));
    }

    /// Apply the guarded settings reply only to the matching Terminals visit.
    pub(crate) fn terminal_hooks_answer(
        &mut self,
        expected: &ConnectionContext,
        ticket: Ticket,
        result: Result<TerminalHooks, Problem>,
    ) {
        let current = hooks_context(self);
        let state = &mut self.areas.terminal_profiles;
        let Some(open) = state.hooks.as_mut().filter(|open| {
            current.as_ref() == Some(expected)
                && &open.context == expected
                && open.pending == Some(ticket)
        }) else {
            return;
        };
        open.pending = None;
        match result {
            Ok(policy) => open.confirmed = Some(policy),
            Err(problem) => open.refused = Some(problem),
        }
    }
}

fn hooks_context(shell: &Shell) -> Option<ConnectionContext> {
    // The browser Link currently refuses node settings requests.
    if cfg!(target_arch = "wasm32")
        || shell.route != Route::Settings
        || shell.areas.settings.section != Section::Terminals
    {
        return None;
    }
    let machine = crate::areas::settings::chosen_machine(shell)?;
    if machine.reach != Reach::Online || !TerminalHooks::supported(machine.protocol?) {
        return None;
    }
    machine.connection_context()
}

pub(super) fn render(
    shell: &Shell,
    tokens: &Tokens,
    compact: bool,
    cx: &mut Context<'_, Shell>,
) -> Option<Div> {
    let open = shell.areas.terminal_profiles.hooks.as_ref()?;
    if hooks_context(shell).as_ref() != Some(&open.context) {
        return None;
    }
    let words = shell.words.terminal_profiles();
    let control = hook_control(open, shell, tokens, compact, cx);
    let title = div()
        .type_(Type::Body)
        .text_color(tokens.neutral.foreground)
        .child(words.hooks_title())
        .into_any_element();
    let error = open.refused.map(|problem| match problem {
        Problem::Refused(
            vessel_proto::ErrorCode::Forbidden | vessel_proto::ErrorCode::Unauthorized,
        ) => words.forbidden().into(),
        Problem::Offline | Problem::Refused(_) => words.hooks_refused().into(),
    });
    Some(
        settings::card(tokens)
            .mb(px(S4))
            .child(settings::row_titled(
                title,
                Some(words.hooks_hint().into()),
                error,
                control,
                true,
                compact,
                tokens,
            )),
    )
}

fn hook_control(
    open: &Open,
    shell: &Shell,
    tokens: &Tokens,
    compact: bool,
    cx: &mut Context<'_, Shell>,
) -> Option<AnyElement> {
    let words = shell.words.terminal_profiles();
    if let Some(policy) = open.confirmed {
        let on = policy == TerminalHooks::Enabled;
        let enabled = open.pending.is_none();
        let toggle = switch("terminal-agent-hooks", on, enabled, compact, 0, tokens)
            .role(gpui::Role::Switch)
            .aria_label(words.hooks_title())
            .aria_toggled(if on {
                gpui::Toggled::True
            } else {
                gpui::Toggled::False
            });
        let toggle = if enabled {
            let next = if on {
                TerminalHooks::Disabled
            } else {
                TerminalHooks::Enabled
            };
            let expected = open.context.clone();
            toggle.on_click(cx.listener(move |shell, _, _, cx| {
                if hooks_context(shell).as_ref() == Some(&expected) {
                    shell.request_terminal_hooks(Request::TerminalHooks(Some(next)));
                    cx.notify();
                }
            }))
        } else {
            toggle
        };
        Some(toggle.into_any_element())
    } else if open.refused.is_some() {
        let expected = open.context.clone();
        Some(
            outline_button(
                "terminal-agent-hooks-retry",
                words.hooks_retry(),
                true,
                tokens,
            )
            .on_click(cx.listener(move |shell, _, _, cx| {
                if hooks_context(shell).as_ref() == Some(&expected) {
                    shell.request_terminal_hooks(Request::TerminalHooks(None));
                    cx.notify();
                }
            }))
            .into_any_element(),
        )
    } else {
        None
    }
}
