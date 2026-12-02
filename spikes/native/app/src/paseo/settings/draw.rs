//! Settings chrome and selected provider/profile details. All controls reuse
//! the native kit and send typed changes back to the host-bound entity.

use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, Context, Div, ElementId, InteractiveElement as _, IntoElement, ParentElement as _,
    Render, SharedString, StatefulInteractiveElement as _, Styled as _, Window, div, px,
};
use vessel_app_kit::{
    ButtonKind, ButtonState, ControlSizing, Tokens, Type, TypeExt as _, breakpoint,
    button_with_kind_at, settings, theme::spacing,
};
use vessel_app_link::paseo::settings::{
    AgentProfile, HostSettings, HostSwitch, Provider, ProviderStatus,
};

use super::{Change, Connection, PROFILE_NAME_LABEL, SettingsView};

const PAGE_WIDTH: f32 = 740.0;
const SWITCHES: [(HostSwitch, &str, &str); 5] = [
    (
        HostSwitch::InjectTools,
        "Inject Paseo tools into agents",
        "tools",
    ),
    (
        HostSwitch::AutoArchiveAfterMerge,
        "Auto-archive workspaces after merge",
        "archive",
    ),
    (
        HostSwitch::TerminalAgentHooks,
        "Enable terminal agent hooks",
        "hooks",
    ),
    (
        HostSwitch::IdleRuntimeCleanup,
        "Clean up idle agent runtimes",
        "idle",
    ),
    (
        HostSwitch::ResumeOnStartup,
        "Resume interrupted agents on startup",
        "resume",
    ),
];

impl Render for SettingsView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let tokens = vessel_app_kit::tokens(cx);
        let surface = Surface {
            tokens: &tokens,
            compact: breakpoint::phone(window),
            busy: self.busy,
        };
        let heading = div()
            .type_(Type::Label)
            .text_color(tokens.text_primary)
            .child(self.host_label.clone());
        let body = match self.connection {
            Connection::Connecting => surface.message("Connecting to the selected host…"),
            Connection::Offline(error) => div()
                .child(surface.message("The selected host is offline."))
                .child(surface.error(&error.to_string())),
            Connection::Online(_) => self.online(&surface, cx),
        };
        div()
            .id("paseo-host-settings")
            .size_full()
            .overflow_y_scroll()
            .bg(tokens.bg_base)
            .child(
                div()
                    .mx_auto()
                    .w_full()
                    .max_w(px(PAGE_WIDTH))
                    .p(px(spacing::S6))
                    .child(super::local_preferences::draw::render(
                        self,
                        &tokens,
                        surface.compact,
                        cx,
                    ))
                    .child(heading)
                    .child(body),
            )
    }
}

impl SettingsView {
    fn online(&self, surface: &Surface<'_>, cx: &mut Context<'_, Self>) -> Div {
        let refresh = surface.button(
            "settings-reload",
            "Refresh",
            ButtonKind::Secondary,
            cx,
            |view, _, cx| view.reload(false, cx),
        );
        let mut body = div()
            .flex()
            .flex_col()
            .gap(px(spacing::S3))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(surface.message(if self.busy {
                        "Waiting for the host…"
                    } else {
                        "Host settings"
                    }))
                    .child(refresh),
            )
            .children(
                self.config_notice
                    .as_deref()
                    .map(|message| surface.error(message)),
            );
        if let Some((success, message)) = &self.save_notice {
            body = body.child(if *success {
                surface.message(message)
            } else {
                surface.error(message)
            });
        }
        if let Some(config) = &self.config {
            body = body.child(surface.host(config, cx));
        }
        body = body.child(self.provider_section(surface, cx));
        if let Some(config) = &self.config {
            body = body.child(self.profile_section(config.profiles(), surface, cx));
        }
        body
    }

    fn provider_section(&self, surface: &Surface<'_>, cx: &mut Context<'_, Self>) -> Div {
        let mut card = settings::card(surface.tokens);
        if let Some(message) = self.providers_notice.as_deref() {
            card = card.child(surface.empty(message));
        } else if let Some(providers) = &self.providers {
            if providers.is_empty() {
                card = card.child(surface.empty("This host reported no providers."));
            }
            for (index, provider) in providers.iter().enumerate() {
                card = card.child(self.provider_row(provider, index == 0, surface, cx));
                if self.selected_provider.as_deref() == Some(provider.provider.as_str()) {
                    card = card.child(surface.provider_details(provider, self.config.as_ref(), cx));
                }
            }
        } else if self.busy {
            card = card.child(surface.empty("Loading providers…"));
        }
        let retry = surface.button(
            "settings-recheck-providers",
            "Recheck providers",
            ButtonKind::Secondary,
            cx,
            |view, _, cx| view.reload(true, cx),
        );
        settings::section_with_trailing("Providers", card, Some(retry), surface.tokens)
    }

    fn provider_row(
        &self,
        provider: &Provider,
        first: bool,
        surface: &Surface<'_>,
        cx: &mut Context<'_, Self>,
    ) -> Div {
        let id = provider.provider.clone();
        let selected = self.selected_provider.as_deref() == Some(id.as_str());
        let enabled = self
            .config
            .as_ref()
            .map_or(provider.enabled, |config| config.provider_enabled(provider));
        let status = if enabled {
            match provider.status {
                ProviderStatus::Ready => "Ready",
                ProviderStatus::Loading => "Checking availability…",
                ProviderStatus::Error => "Provider check failed",
                ProviderStatus::Unavailable => "Unavailable",
            }
        } else {
            "Disabled on this host"
        };
        let select = surface.button(
            row_id("provider", &id),
            if selected { "Close details" } else { "Details" },
            ButtonKind::Secondary,
            cx,
            move |view, _, cx| {
                view.selected_provider = (!selected).then(|| id.clone());
                cx.notify();
            },
        );
        surface.row(
            provider.label().to_owned(),
            Some(status.into()),
            Some(select),
            first,
        )
    }

    fn profile_section(
        &self,
        profiles: &[AgentProfile],
        surface: &Surface<'_>,
        cx: &mut Context<'_, Self>,
    ) -> Div {
        let mut card = settings::card(surface.tokens);
        for (index, profile) in profiles.iter().enumerate() {
            let id = profile.id.clone();
            let name = profile.name.clone();
            let selected = self.selected_profile.as_deref() == Some(id.as_str());
            let select = surface.button(
                row_id("profile", &id),
                if selected {
                    "Close profile"
                } else {
                    "Open profile"
                },
                ButtonKind::Secondary,
                cx,
                move |view, window, cx| {
                    view.selected_profile = (!selected).then(|| id.clone());
                    if !selected {
                        view.profile_name.set_text(&name, window, cx);
                    }
                    cx.notify();
                },
            );
            card = card.child(surface.row(
                profile.name.clone(),
                Some(profile.provider.clone().into()),
                Some(select),
                index == 0,
            ));
            if selected {
                card = card.child(self.profile_details(profile, surface, cx));
            }
        }
        if profiles.is_empty() {
            card = card.child(surface.empty("This host has no agent profiles."));
        }
        settings::section("Agent profiles", card, surface.tokens)
    }

    fn profile_details(
        &self,
        profile: &AgentProfile,
        surface: &Surface<'_>,
        cx: &mut Context<'_, Self>,
    ) -> Div {
        let field = self
            .profile_name
            .element(surface.tokens, surface.compact, cx);
        let save = surface.button(
            "profile-save-name",
            "Save name",
            ButtonKind::Primary,
            cx,
            |view, _, cx| {
                let name = view.profile_name.text(cx);
                view.rename(&name, cx);
            },
        );
        let details = [
            profile
                .model
                .as_deref()
                .map(|model| format!("Model · {model}")),
            profile
                .mode_id
                .as_deref()
                .map(|mode| format!("Mode · {mode}")),
            profile
                .thinking_option_id
                .as_deref()
                .map(|thinking| format!("Thinking · {thinking}")),
        ];
        div()
            .flex()
            .flex_col()
            .items_start()
            .gap(px(spacing::S2))
            .p(px(spacing::S4))
            .children(
                details
                    .into_iter()
                    .flatten()
                    .map(|text| surface.message(text)),
            )
            // Editing starts with the current name entered, so the field's
            // placeholder cannot serve as its visible label.
            .child(surface.message(PROFILE_NAME_LABEL))
            .child(field)
            .child(save)
    }
}

struct Surface<'a> {
    tokens: &'a Tokens,
    compact: bool,
    busy: bool,
}

impl Surface<'_> {
    fn host(&self, config: &HostSettings, cx: &mut Context<'_, SettingsView>) -> Div {
        let mut card = settings::card(self.tokens);
        for (index, (setting, title, id)) in SWITCHES.into_iter().enumerate() {
            let value = config.enabled(setting);
            let switch = self.switch(id, title, value, cx, move |view, cx| {
                if let Some(value) = value {
                    view.save(Change::Switch(setting, !value), cx);
                }
            });
            let hint = match value {
                Some(true) => "On",
                Some(false) => "Off",
                None => "Unavailable on this host",
            };
            let hint = Some(hint.into());
            card = card.child(self.row(title, hint, Some(switch), index == 0));
        }
        settings::section("Daemon defaults", card, self.tokens)
    }

    fn provider_details(
        &self,
        provider: &Provider,
        config: Option<&HostSettings>,
        cx: &mut Context<'_, SettingsView>,
    ) -> Div {
        let id = provider.provider.clone();
        let enabled = config.map(|config| config.provider_enabled(provider));
        let title = format!("Enable {}", provider.label());
        let control = self.switch(
            row_id("enable-provider", &id),
            title.clone(),
            enabled,
            cx,
            move |view, cx| {
                if let Some(enabled) = enabled {
                    view.save(Change::Provider(id.clone(), !enabled), cx);
                }
            },
        );
        let mut details = div().child(self.row(title, None, Some(control), false));
        if !provider.models.is_empty() {
            let mut labels = provider
                .models
                .iter()
                .filter(|model| model.is_selectable != Some(false))
                .map(|model| model.label.as_str())
                .peekable();
            if labels.peek().is_some() {
                let list = labels.collect::<Vec<_>>().join(", ");
                details = details.child(self.row("Models", Some(list.into()), None, false));
            }
        }
        if !provider.modes.is_empty() {
            let list = provider
                .modes
                .iter()
                .map(|mode| mode.label.as_str())
                .collect::<Vec<_>>()
                .join(", ");
            details = details.child(self.row("Modes", Some(list.into()), None, false));
        }
        details
    }

    fn row(
        &self,
        title: impl Into<SharedString>,
        hint: Option<SharedString>,
        control: Option<AnyElement>,
        first: bool,
    ) -> Div {
        settings::row_at(title, hint, None, control, first, self.compact, self.tokens)
    }

    fn empty(&self, text: &str) -> Div {
        self.row(text.to_owned(), None, None, true)
    }

    fn message(&self, message: impl Into<SharedString>) -> Div {
        div()
            .type_(Type::Meta)
            .text_color(self.tokens.text_secondary)
            .child(message.into())
    }

    fn error(&self, message: &str) -> Div {
        self.message(message.to_owned())
            .text_color(self.tokens.danger)
    }

    fn button(
        &self,
        id: impl Into<ElementId>,
        label: &'static str,
        kind: ButtonKind,
        cx: &mut Context<'_, SettingsView>,
        on_click: impl Fn(&mut SettingsView, &mut Window, &mut Context<'_, SettingsView>) + 'static,
    ) -> AnyElement {
        let state = if self.busy {
            ButtonState::Disabled
        } else {
            ButtonState::Enabled
        };
        let sizing = if self.compact {
            ControlSizing::Touch
        } else {
            ControlSizing::Pointer
        };
        button_with_kind_at(id, label, kind, state, sizing, self.tokens)
            .when(!self.busy, |button| {
                button.on_click(cx.listener(move |view, _, window, cx| on_click(view, window, cx)))
            })
            .into_any_element()
    }

    fn switch(
        &self,
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        value: Option<bool>,
        cx: &mut Context<'_, SettingsView>,
        on_click: impl Fn(&mut SettingsView, &mut Context<'_, SettingsView>) + 'static,
    ) -> AnyElement {
        let enabled = value.is_some() && !self.busy;
        let selected = value == Some(true);
        settings::switch(id, selected, enabled, self.compact, 0, self.tokens)
            .role(gpui::Role::CheckBox)
            .aria_label(title)
            .aria_toggled(if selected {
                gpui::Toggled::True
            } else {
                gpui::Toggled::False
            })
            .when(enabled, |switch| {
                switch.on_click(cx.listener(move |view, _, _, cx| on_click(view, cx)))
            })
            .into_any_element()
    }
}

fn row_id(prefix: &str, id: &str) -> ElementId {
    ElementId::Name(format!("paseo-settings-{prefix}-{id}").into())
}
