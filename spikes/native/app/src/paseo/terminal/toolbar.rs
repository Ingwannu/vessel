//! Workspace shell tabs, detached-shell entry points and the two launch catalogs.

use vessel_app_kit::theme::spacing::{S2, S3};
use vessel_app_kit::ui::{
    AnyElement, Context, InteractiveElement as _, IntoElement as _, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, div, px,
};
use vessel_app_kit::{ButtonKind, ButtonState, Tokens, Type, TypeExt as _, button_with_kind};
use vessel_app_link::paseo::terminals::{Script, ScriptAction, ScriptLifecycle};

use super::worker::{Action, Catalog, Stage, TabKind};
use super::{Page, enabled};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Drawer {
    Profiles,
    Scripts,
}

impl Page {
    pub(super) fn toolbar(
        &self,
        ready: bool,
        tokens: &Tokens,
        cx: &Context<'_, Self>,
    ) -> AnyElement {
        let active = ready
            && self.workspace.is_some()
            && self.state.generation.is_some()
            && !matches!(self.state.stage, Stage::Offline | Stage::Loading);
        let can_create = active && !matches!(self.state.stage, Stage::Creating | Stage::Attaching);
        let tabs = self.tabs(active, ready, tokens, cx);
        let menu = div()
            .flex()
            .items_center()
            .flex_wrap()
            .gap(px(S2))
            .child(
                button_with_kind(
                    "paseo-terminal-new",
                    "New terminal",
                    ButtonKind::Primary,
                    enabled(can_create),
                    tokens,
                )
                .on_click(cx.listener(|view, _, _, cx| view.create(None, cx))),
            )
            .child(
                button_with_kind(
                    "paseo-terminal-profiles",
                    "Terminal profiles",
                    ButtonKind::Secondary,
                    enabled(ready),
                    tokens,
                )
                .on_click(cx.listener(|view, _, _, cx| view.toggle(Drawer::Profiles, cx))),
            )
            .child(
                button_with_kind(
                    "paseo-terminal-scripts",
                    "Workspace scripts",
                    ButtonKind::Secondary,
                    enabled(ready),
                    tokens,
                )
                .on_click(cx.listener(|view, _, _, cx| view.toggle(Drawer::Scripts, cx))),
            );
        let drawer = match self.drawer {
            Some(Drawer::Profiles) if ready => Some(self.profiles(can_create, tokens, cx)),
            Some(Drawer::Scripts) if ready => Some(self.scripts(active, tokens, cx)),
            Some(Drawer::Profiles | Drawer::Scripts) | None => None,
        };
        div()
            .flex()
            .flex_col()
            .gap(px(S2))
            .px(px(S3))
            .py(px(S2))
            .child(menu)
            .child(tabs)
            .children(drawer)
            .into_any_element()
    }

    fn tabs(
        &self,
        active: bool,
        ready: bool,
        tokens: &Tokens,
        cx: &Context<'_, Self>,
    ) -> AnyElement {
        let selected = self.state.selected.as_ref();
        let tabs = self
            .state
            .tabs
            .iter()
            .enumerate()
            .filter(|_| ready)
            .map(|(index, tab)| {
                let id = tab.id.clone();
                let chosen = selected == Some(&id);
                let kind = if chosen {
                    ButtonKind::Primary
                } else {
                    ButtonKind::Secondary
                };
                button_with_kind(
                    ("paseo-terminal-tab", index),
                    tab.label.clone(),
                    kind,
                    enabled(active),
                    tokens,
                )
                .role(gpui::Role::Tab)
                .aria_selected(chosen)
                .on_click(cx.listener(move |view, _, _, cx| view.select(id.clone(), cx)))
                .into_any_element()
            });
        let close = active
            && self.state.tabs.iter().any(|tab| {
                selected == Some(&tab.id)
                    && tab.kind == TabKind::Shell
                    && self
                        .state
                        .terminals
                        .iter()
                        .any(|terminal| terminal.id() == &tab.id)
            });
        let detachable = active && selected.is_some();
        div()
            .flex()
            .items_center()
            .flex_wrap()
            .gap(px(S2))
            .child(
                div()
                    .id("paseo-terminal-tabs")
                    .role(gpui::Role::TabList)
                    .flex()
                    .flex_wrap()
                    .gap(px(S2))
                    .children(tabs),
            )
            .children(detachable.then(|| {
                button_with_kind(
                    "paseo-terminal-detach",
                    "Detach tab",
                    ButtonKind::Secondary,
                    ButtonState::Enabled,
                    tokens,
                )
                .on_click(cx.listener(|view, _, _, cx| view.detach(cx)))
            }))
            .children(close.then(|| {
                button_with_kind(
                    "paseo-terminal-close",
                    "Close terminal",
                    ButtonKind::Secondary,
                    ButtonState::Enabled,
                    tokens,
                )
                .on_click(cx.listener(|view, _, window, cx| view.ask_close(window, cx)))
            }))
            .children(self.detached_shells(active, tokens, cx))
            .into_any_element()
    }

    fn detached_shells(
        &self,
        active: bool,
        tokens: &Tokens,
        cx: &Context<'_, Self>,
    ) -> Vec<AnyElement> {
        self.state
            .terminals
            .iter()
            .enumerate()
            .filter(|(_, terminal)| {
                active
                    && !terminal.is_script()
                    && !self.state.tabs.iter().any(|tab| &tab.id == terminal.id())
            })
            .map(|(index, terminal)| {
                let id = terminal.id().clone();
                button_with_kind(
                    ("paseo-terminal-reopen", index),
                    format!("Reopen {}", terminal.label()),
                    ButtonKind::Secondary,
                    ButtonState::Enabled,
                    tokens,
                )
                .on_click(cx.listener(move |view, _, _, cx| view.select(id.clone(), cx)))
                .into_any_element()
            })
            .collect()
    }

    fn profiles(&self, active: bool, tokens: &Tokens, cx: &Context<'_, Self>) -> AnyElement {
        let choices = self
            .state
            .profiles
            .entries()
            .iter()
            .enumerate()
            .map(|(index, profile)| {
                let id = profile.id().clone();
                button_with_kind(
                    ("paseo-terminal-profile", index),
                    profile.label().to_owned(),
                    ButtonKind::Secondary,
                    enabled(active),
                    tokens,
                )
                .on_click(cx.listener(move |view, _, _, cx| view.create(Some(id.clone()), cx)))
                .into_any_element()
            });
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(S2))
            .children(self.catalog_copy(
                &self.state.profiles,
                "Loading terminal profiles…",
                "No terminal profiles advertised by this host",
                "Terminal profiles unavailable",
                tokens,
            ))
            .children(choices)
            .into_any_element()
    }

    fn scripts(&self, active: bool, tokens: &Tokens, cx: &Context<'_, Self>) -> AnyElement {
        let rows = self
            .state
            .scripts
            .entries()
            .iter()
            .enumerate()
            .map(|(index, script)| Self::script_row(index, script, active, tokens, cx));
        div()
            .flex()
            .flex_col()
            .gap(px(S2))
            .children(self.catalog_copy(
                &self.state.scripts,
                "Loading workspace scripts…",
                "No scripts configured for this workspace",
                "Workspace scripts unavailable",
                tokens,
            ))
            .children(rows)
            .into_any_element()
    }

    fn script_row(
        index: usize,
        script: &Script,
        active: bool,
        tokens: &Tokens,
        cx: &Context<'_, Self>,
    ) -> AnyElement {
        let name = script.name();
        let target = name.clone();
        let output = name.clone();
        let (action, verb) = match script.lifecycle() {
            ScriptLifecycle::Running => (ScriptAction::Stop, "Stop"),
            ScriptLifecycle::Stopped => (ScriptAction::Run, "Run"),
        };
        let status = script_status(script);
        div()
            .flex()
            .items_center()
            .flex_wrap()
            .gap(px(S2))
            .child(
                div()
                    .type_(Type::Meta)
                    .child(format!("{} · {status}", name.label())),
            )
            .child(
                button_with_kind(
                    ("paseo-terminal-script-action", index),
                    format!("{verb} {}", name.label()),
                    ButtonKind::Secondary,
                    enabled(active),
                    tokens,
                )
                .on_click(cx.listener(move |view, _, _, cx| {
                    if view.action(
                        Action::Script {
                            name: target.clone(),
                            action,
                        },
                        cx,
                    ) && action == ScriptAction::Run
                    {
                        view.focus_next = true;
                    }
                })),
            )
            .children(script.terminal().map(|_| {
                button_with_kind(
                    ("paseo-terminal-script-output", index),
                    format!("View output {}", name.label()),
                    ButtonKind::Secondary,
                    enabled(active),
                    tokens,
                )
                .on_click(cx.listener(move |view, _, _, cx| {
                    if view.action(Action::ScriptOutput(output.clone()), cx) {
                        view.focus_next = true;
                    }
                }))
            }))
            .into_any_element()
    }

    fn catalog_copy<T>(
        &self,
        catalog: &Catalog<T>,
        loading: &'static str,
        empty: &'static str,
        unavailable: &'static str,
        tokens: &Tokens,
    ) -> Option<AnyElement> {
        let text = match catalog {
            Catalog::Loading if self.state.generation.is_none() => "Host is not connected",
            Catalog::Loading => loading,
            Catalog::Ready(entries) if entries.is_empty() => empty,
            Catalog::Ready(_) => return None,
            Catalog::Unavailable => unavailable,
        };
        Some(
            div()
                .type_(Type::Meta)
                .text_color(tokens.neutral.foreground_muted)
                .child(text)
                .into_any_element(),
        )
    }
}

fn script_status(script: &Script) -> String {
    match (script.lifecycle(), script.exit_code()) {
        (ScriptLifecycle::Running, _) => "Running".to_owned(),
        (ScriptLifecycle::Stopped, Some(code)) => format!("Exited with status {code}"),
        (ScriptLifecycle::Stopped, None) => "Stopped".to_owned(),
    }
}
