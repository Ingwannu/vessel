//! Settings › Agents for the chosen machine. Owns the ordinary settings read
//! and the separate idle, tools, prompt and startup recovery UI operations.

mod prompt;
mod recovery;

use vessel_app_kit::assets::Glyph;
use vessel_app_kit::settings::{self, switch};
use vessel_app_kit::theme::spacing;
use vessel_app_kit::tooltip::Place;
use vessel_app_kit::ui::{
    AnyElement, Context, InteractiveElement as _, IntoElement as _, ParentElement as _,
    SharedString, StatefulInteractiveElement as _, Styled as _, Window, div, px,
};
use vessel_app_kit::{DialogState, Tokens, Tooltips, Type, TypeExt as _, glyph};
use vessel_app_link::Command;
use vessel_app_link::node_settings::{Answer, Ask, Reply, Request};
use vessel_app_view::connection::ConnectionContext;
use vessel_app_view::devices::{Ticket, Tickets};
use vessel_app_view::idle_release::{Card, Page, Problem, Switch};
use vessel_app_view::localization::{Number, Translator};
use vessel_app_view::restart_recovery as recovery_view;
use vessel_app_view::settings::Section;
use vessel_app_view::{Machine, Reach};
use vessel_proto::{ErrorCode, ProtocolVersion};

use crate::routes::Route;
use crate::shell::Shell;

/// The info mark's hit area is padded a step and pulled back as far, so
/// the glyph sits on the title's line while the target is larger.
const TIP_PULL: f32 = -4.0;

/// The settings and editor are scoped to one authenticated admission.
struct Open {
    context: ConnectionContext,
    protocol: Option<ProtocolVersion>,
    page: Page,
    recovery: recovery_view::Page,
    idle_turns: u64,
    idle_hint: Option<SharedString>,
    tools_turns: u64,
    recovery_turns: u64,
}

impl Open {
    // The confirmed delay survives a locale change and an in-flight toggle.
    // Prepare its sentence here so the settings draw only borrows cached text.
    fn translate_idle_hint(&mut self, catalog: &'static Translator) {
        self.idle_hint = match self.page.card(self.protocol) {
            Card::Switch(Switch {
                minutes: Some(minutes),
                ..
            }) if minutes != 60 => catalog
                .host_agents()
                .idle_minutes(Number::count(u32::from(minutes)))
                .ok()
                .map(SharedString::from),
            Card::Reading | Card::Failed(_) | Card::TooOld | Card::Switch(_) => None,
        };
    }
}

/// State of Settings › Agents.
pub(super) struct State {
    open: Option<Open>,
    tickets: Tickets,
    tips: Tooltips,
    info: Place,
    prompt: Option<prompt::Editor>,
    prompt_dialog: DialogState,
    recovery: recovery::Ui,
}

impl State {
    pub(super) fn new(cx: &mut Context<'_, Shell>) -> Self {
        Self {
            open: None,
            tickets: Tickets::default(),
            tips: Tooltips::new(),
            info: Place::default(),
            prompt: None,
            prompt_dialog: DialogState::new(cx),
            recovery: recovery::Ui::new(cx),
        }
    }
}

impl Shell {
    /// Read once per visit and connection. Discard private text when either ends.
    pub(super) fn settle_host_agents(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        let target = self.host_agents_machine().and_then(|machine| {
            if vessel_app_kit::breakpoint::phone(window) && !self.areas.settings.pushed {
                return None;
            }
            Some((machine.connection_context()?, machine.protocol))
        });
        let state = &mut self.areas.settings.host_agents;
        let Some((context, protocol)) = target else {
            state.open = None;
            state.discard_prompt(window, cx);
            state.recovery.dismiss(window, cx);
            return;
        };
        if let Some(open) = state.open.as_mut()
            && open.context == context
        {
            if open.protocol != protocol {
                open.protocol = protocol;
                open.translate_idle_hint(self.words);
            }
            state.settle_prompt(self.words, window, cx);
            state.recovery.settle(window, cx);
            return;
        }
        state.open = None;
        state.discard_prompt(window, cx);
        state.recovery.dismiss(window, cx);
        let Ok(ticket) = state.tickets.next_ticket() else {
            return;
        };
        let recovery_ticket = recovery_view::supported(protocol)
            .then(|| state.tickets.next_ticket().ok())
            .flatten();
        state.open = Some(Open {
            page: Page::reading(context.machine().clone(), ticket),
            recovery: recovery_view::Page::reading(recovery_ticket),
            context: context.clone(),
            protocol,
            idle_turns: 0,
            idle_hint: None,
            tools_turns: 0,
            recovery_turns: 0,
        });
        state.tips = Tooltips::new();
        self.host_settings_request(context.clone(), ticket, Request::Read);
        if let Some(ticket) = recovery_ticket {
            self.host_settings_request(context, ticket, Request::ReadRecovery);
        }
    }

    /// Rerender the confirmed delay without reading or updating the host.
    pub(crate) fn refresh_host_agents_words(&mut self) {
        if let Some(open) = self.areas.settings.host_agents.open.as_mut() {
            open.translate_idle_hint(self.words);
        }
    }

    fn host_agents_machine(&self) -> Option<&Machine> {
        super::choices::chosen_machine(self).filter(|machine| {
            self.route == Route::Settings
                && self.areas.settings.section == Section::Agents
                && machine.reach == Reach::Online
        })
    }

    fn host_agents_context(&self) -> Option<ConnectionContext> {
        self.host_agents_machine()?.connection_context()
    }

    fn host_settings_request(
        &mut self,
        context: ConnectionContext,
        ticket: Ticket,
        request: Request,
    ) {
        self.command(Command::NodeSettings(Ask {
            context,
            ticket,
            request,
        }));
    }

    fn idle_toggle(&mut self, cx: &mut Context<'_, Self>) {
        let context = self.host_agents_context();
        let state = &mut self.areas.settings.host_agents;
        let (Some(open), Ok(ticket)) = (state.open.as_mut(), state.tickets.next_ticket()) else {
            return;
        };
        if context.as_ref() != Some(&open.context) {
            return;
        }
        let Some(change) = open.page.toggle(ticket) else {
            return;
        };
        open.idle_turns = open.idle_turns.saturating_add(1);
        let context = open.context.clone();
        self.host_settings_request(context, ticket, Request::SetIdle(change));
        cx.notify();
    }

    fn tools_toggle(&mut self, cx: &mut Context<'_, Self>) {
        let context = self.host_agents_context();
        let state = &mut self.areas.settings.host_agents;
        let (Some(open), Ok(ticket)) = (state.open.as_mut(), state.tickets.next_ticket()) else {
            return;
        };
        if context.as_ref() != Some(&open.context) {
            return;
        }
        let Some(change) = open.page.toggle_tools(open.protocol, ticket) else {
            return;
        };
        let context = open.context.clone();
        self.host_settings_request(context, ticket, Request::SetTools(change));
        cx.notify();
    }

    /// Apply a current receipt before exposing it to an editor or switch.
    pub(crate) fn node_settings_answer(&mut self, answer: Answer, cx: &mut Context<'_, Self>) {
        let expected = answer.context.clone();
        let ticket = answer.ticket;
        let Some(reply) = answer.into_reply() else {
            return;
        };
        if let Reply::TerminalHooks(result) = reply {
            self.terminal_hooks_answer(&expected, ticket, result);
            return;
        }
        let context = self.host_agents_context();
        let state = &mut self.areas.settings.host_agents;
        let Some(open) = state
            .open
            .as_mut()
            .filter(|open| context.as_ref() == Some(&expected) && open.context == expected)
        else {
            return;
        };
        match reply {
            Reply::Settings(result) => {
                if open.page.answered(open.context.machine(), ticket, result) {
                    open.translate_idle_hint(self.words);
                }
            }
            Reply::Tools(result) => {
                if open.page.tools_answered(ticket, result) {
                    open.tools_turns = open.tools_turns.saturating_add(1);
                }
            }
            Reply::Prompt(result) => state.prompt_read(ticket, result),
            Reply::Saved(result) => state.prompt_saved(ticket, result, cx),
            Reply::Recovery(result) => open.recovery.read(ticket, result),
            Reply::RecoverySaved(result) => state.recovery_written(ticket, result, cx),
            Reply::TerminalHooks(_) => {}
        }
    }
}

/// The Agents page.
pub(crate) fn render(
    shell: &Shell,
    tokens: &Tokens,
    compact: bool,
    cx: &mut Context<'_, Shell>,
) -> AnyElement {
    let words = shell.words.host_agents();
    let state = &shell.areas.settings.host_agents;
    let body = match state.open.as_ref() {
        Some(open) => match idle_card(open, shell, tokens, compact, cx) {
            Ok(idle) => {
                let recovery = recovery::card(shell, open, tokens, compact, cx);
                if idle.is_none() && recovery.is_none() {
                    return div().into_any_element();
                }
                let cards = div()
                    .flex()
                    .flex_col()
                    .gap(px(spacing::S3))
                    .children(tools_card(open, shell, tokens, compact, cx))
                    .children(
                        open.page
                            .supports_prompt(open.protocol)
                            .then(|| prompt::card(shell, tokens, compact, cx)),
                    )
                    .children(recovery)
                    .children(idle);
                Some(settings::section(
                    Section::Agents.title(shell.words),
                    cards,
                    tokens,
                ))
            }
            Err(Offline) => Some(unavailable(words.offline(), tokens)),
        },
        None => Some(unavailable(words.offline(), tokens)),
    };
    div()
        .flex()
        .flex_col()
        .children(body)
        .children(state.tips.render(tokens))
        .into_any_element()
}

/// Editors and recovery help belong outside the scrolling cards.
pub(super) fn dialogs(
    shell: &Shell,
    tokens: &Tokens,
    window: &Window,
    cx: &mut Context<'_, Shell>,
) -> impl Iterator<Item = AnyElement> {
    [
        prompt::dialog(shell, tokens, window, cx),
        recovery::dialog(shell, tokens, window, cx),
    ]
    .into_iter()
    .flatten()
}

/// The node could not be reached for its settings.
struct Offline;

/// The idle-release card, or nothing while it is read (as Paseo's).
fn idle_card(
    open: &Open,
    shell: &Shell,
    tokens: &Tokens,
    compact: bool,
    cx: &mut Context<'_, Shell>,
) -> Result<Option<gpui::Div>, Offline> {
    let words = shell.words.host_agents();
    let row = match open.page.card(open.protocol) {
        Card::Reading => return Ok(None),
        Card::Failed(Problem::Offline) => return Err(Offline),
        Card::TooOld => settings::row_titled(
            title(shell, tokens, compact),
            Some(SharedString::new_static(words.idle_too_old())),
            None,
            None,
            true,
            compact,
            tokens,
        ),
        Card::Failed(problem @ Problem::Refused(_)) => settings::row_titled(
            title(shell, tokens, compact),
            Some(SharedString::new_static(words.idle_default_hint())),
            Some(refusal(problem, shell).into()),
            None,
            true,
            compact,
            tokens,
        ),
        Card::Switch(value) => switch_row(value, open, shell, tokens, compact, cx),
    };
    Ok(Some(settings::card(tokens).child(row)))
}

/// The row with its switch.
fn switch_row(
    state: Switch,
    open: &Open,
    shell: &Shell,
    tokens: &Tokens,
    compact: bool,
    cx: &mut Context<'_, Shell>,
) -> gpui::Div {
    let words = shell.words.host_agents();
    let mut control = switch(
        "settings-idle-release",
        state.on,
        !state.pending,
        compact,
        open.idle_turns,
        tokens,
    );
    if !state.pending {
        control = control
            .cursor_pointer()
            .on_click(cx.listener(|shell, _event, _window, cx| shell.idle_toggle(cx)));
    }
    settings::row_titled(
        title(shell, tokens, compact),
        Some(
            open.idle_hint
                .clone()
                .unwrap_or_else(|| SharedString::new_static(words.idle_default_hint())),
        ),
        state.refused.map(|problem| refusal(problem, shell).into()),
        Some(control.into_any_element()),
        true,
        compact,
        tokens,
    )
}

fn tools_card(
    open: &Open,
    shell: &Shell,
    tokens: &Tokens,
    compact: bool,
    cx: &mut Context<'_, Shell>,
) -> Option<gpui::Div> {
    let value = open.page.tools(open.protocol)?;
    let words = shell.words.host_agents();
    let on = bool::from(value.injection);
    let mut control = switch(
        "settings-vessel-tools",
        on,
        !value.pending,
        compact,
        open.tools_turns,
        tokens,
    )
    .debug_selector(|| "settings-vessel-tools".to_owned())
    .focusable()
    .tab_stop(true)
    .role(gpui::Role::Switch)
    .aria_label(words.tools_accessible())
    .aria_toggled(if on {
        gpui::Toggled::True
    } else {
        gpui::Toggled::False
    });
    if !value.pending {
        control =
            control.on_click(cx.listener(|shell, _event, _window, cx| shell.tools_toggle(cx)));
    }
    let error = value.refused.map(|problem| match problem {
        Problem::Refused(ErrorCode::Forbidden | ErrorCode::Unauthorized) => {
            words.forbidden().into()
        }
        Problem::Offline | Problem::Refused(_) => words.tools_refused().into(),
    });
    Some(settings::card(tokens).child(settings::row_at(
        words.tools_title(),
        Some(words.tools_hint().into()),
        error,
        Some(control.into_any_element()),
        true,
        compact,
        tokens,
    )))
}

/// "Release idle agents" and its info tip (Paseo's `SettingsInfoTip`: a
/// 16 info glyph, muted, 4 around and pulled 4 to the left, 8 after the
/// title).
fn title(shell: &Shell, tokens: &Tokens, compact: bool) -> AnyElement {
    let words = shell.words.host_agents();
    let state = &shell.areas.settings.host_agents;
    let tip = div()
        .id("settings-idle-release-info")
        .p(px(spacing::S1))
        .ml(px(TIP_PULL))
        .child(glyph(Glyph::Info, 16.0, tokens.neutral.foreground_muted));
    let tip = state.tips.on(
        tip,
        &state.info,
        SharedString::new_static(words.idle_info()),
        compact,
    );
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(spacing::S2))
        .child(
            div()
                .type_(Type::Body)
                .text_color(tokens.neutral.foreground)
                .child(words.idle_title()),
        )
        .child(tip)
        .into_any_element()
}

/// A refused read or change, in words (a node's own text is never shown).
fn refusal(problem: Problem, shell: &Shell) -> &'static str {
    let words = shell.words.host_agents();
    match problem {
        Problem::Refused(ErrorCode::Forbidden | ErrorCode::Unauthorized) => words.idle_forbidden(),
        Problem::Offline | Problem::Refused(_) => words.idle_refused(),
    }
}

/// Paseo's card for a host it cannot reach: one muted sentence, centred.
fn unavailable(text: &'static str, tokens: &Tokens) -> gpui::Div {
    settings::card(tokens).child(
        div()
            .p(px(spacing::S4))
            .flex()
            .justify_center()
            .type_(Type::Body)
            .text_color(tokens.neutral.foreground_muted)
            .child(text),
    )
}
