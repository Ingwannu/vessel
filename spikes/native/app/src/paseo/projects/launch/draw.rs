//! The workspace launch picker uses the existing GPUI buttons and text editors.

use gpui::{
    Context, Div, InteractiveElement as _, IntoElement, ParentElement as _, Render,
    StatefulInteractiveElement as _, Styled as _, Window, div, prelude::FluentBuilder as _, px,
};
use vessel_app_kit::{
    Tokens, button, flow_sheet::flow_error, outline_button, theme::spacing, tokens,
};
use vessel_app_link::paseo::projects::creation::{LaunchPreset, ModeChoice, PresetKey};

use super::super::draw::{heading, note, section};
use super::{AgentLaunchForm, Operation, Recovery, State};

impl Render for AgentLaunchForm {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let tokens = tokens(cx);
        let mut form = section()
            .w_full()
            .gap(px(spacing::S3))
            .child(heading("New agent"));
        if let State::Created(_) = self.state {
            return form
                .child(note("Agent created", &tokens))
                .child(self.completed_actions(&tokens, cx));
        }
        form = form
            .child(self.fields(&tokens, cx))
            .child(self.status_controls(&tokens, cx));
        if self.editable() {
            form = form.child(self.launch_choices(&tokens, cx));
        }
        form
    }
}

impl AgentLaunchForm {
    fn fields(&self, tokens: &Tokens, cx: &mut Context<'_, Self>) -> Div {
        section()
            .w_full()
            .child(
                div()
                    .w_full()
                    .debug_selector(|| "paseo-agent-create-title".to_owned())
                    .child(self.title.element(tokens, false, cx)),
            )
            .child(
                div()
                    .w_full()
                    .debug_selector(|| "paseo-agent-create-prompt".to_owned())
                    .child(self.prompt.element(tokens, false, cx)),
            )
    }

    fn launch_choices(&self, tokens: &Tokens, cx: &Context<'_, Self>) -> Div {
        let online = self.active_generation(cx).is_some();
        let refresh = online && self.catalog_task.is_none();
        let mut choices = section().child(
            outline_button(
                "paseo-agent-create-reload",
                "Refresh launch choices",
                refresh,
                tokens,
            )
            .when(refresh, |button| {
                button.on_click(cx.listener(|this, _, _, cx| this.refresh_catalog(cx)))
            }),
        );
        if let Some(error) = &self.catalog_fault {
            choices = choices.child(flow_error(error.clone(), tokens));
        }
        let Some(catalog) = &self.catalog else {
            return if self.catalog_task.is_some() {
                choices.child(note("Loading profiles and modes…", tokens))
            } else {
                choices
            };
        };
        if catalog.presets.is_empty() {
            return choices.child(note("No providers are ready on this host", tokens));
        }
        choices = choices.child(note("Launch profile or provider", tokens));
        let mut rows = div().flex().flex_wrap().gap(px(spacing::S2));
        for preset in &catalog.presets {
            rows = rows.child(self.preset_button(preset, online, tokens, cx));
        }
        choices
            .child(rows)
            .children(
                self.chosen_preset()
                    .map(|preset| self.mode_choices(preset, online, tokens, cx)),
            )
            .child(self.submit_button(online, tokens, cx))
    }

    fn preset_button(
        &self,
        preset: &LaunchPreset,
        online: bool,
        tokens: &Tokens,
        cx: &Context<'_, Self>,
    ) -> gpui::Stateful<Div> {
        let key = preset.key.clone();
        let (debug, label) = match &key {
            PresetKey::Profile(id) => (
                format!("paseo-agent-profile-{id}"),
                format!("{} · {}", preset.label, preset.provider_label),
            ),
            PresetKey::Provider(id) => (format!("paseo-agent-provider-{id}"), preset.label.clone()),
        };
        button(
            debug.clone(),
            label,
            self.preset.as_ref() == Some(&key),
            tokens,
        )
        .debug_selector(move || debug.clone())
        .when(online, |row| {
            row.on_click(cx.listener(move |this, _, _, cx| this.choose_preset(key.clone(), cx)))
        })
    }

    fn mode_choices(
        &self,
        preset: &LaunchPreset,
        online: bool,
        tokens: &Tokens,
        cx: &Context<'_, Self>,
    ) -> Div {
        let selected = match &self.mode {
            ModeChoice::Preset => preset.profile_mode(),
            ModeChoice::ProviderDefault => None,
            ModeChoice::Advertised(id) => Some(id.as_str()),
        };
        let mut rows = div().flex().flex_wrap().gap(px(spacing::S2)).child(
            button(
                "paseo-agent-mode-default",
                "Provider default",
                selected.is_none(),
                tokens,
            )
            .when(online, |row| {
                row.on_click(
                    cx.listener(|this, _, _, cx| this.choose_mode(ModeChoice::ProviderDefault, cx)),
                )
            }),
        );
        for mode in preset.modes.iter() {
            let id = mode.id.clone();
            let key = format!("paseo-agent-mode-{id}");
            rows = rows.child(
                button(
                    key.clone(),
                    mode.label.clone(),
                    selected == Some(mode.id.as_str()),
                    tokens,
                )
                .debug_selector(move || key.clone())
                .when(online, |row| {
                    row.on_click(cx.listener(move |this, _, _, cx| {
                        this.choose_mode(ModeChoice::Advertised(id.clone()), cx);
                    }))
                }),
            );
        }
        let mut modes = section().child(note("Mode", tokens)).child(rows);
        if let Some(model) = preset.profile_model() {
            modes = modes.child(note(format!("Model · {model}"), tokens));
        }
        if !preset.mode_available(&self.mode) {
            modes = modes.child(flow_error(
                "This profile’s mode is unavailable. Choose a mode to continue.",
                tokens,
            ));
        }
        modes
    }

    fn submit_button(
        &self,
        online: bool,
        tokens: &Tokens,
        cx: &Context<'_, Self>,
    ) -> gpui::Stateful<Div> {
        let ready = online
            && self
                .chosen_preset()
                .is_some_and(|preset| preset.mode_available(&self.mode));
        outline_button("paseo-agent-create-submit", "Create agent", ready, tokens)
            .debug_selector(|| "paseo-agent-create-submit".to_owned())
            .when(ready, |row| {
                row.on_click(cx.listener(|this, _, _, cx| this.submit_draft(cx)))
            })
    }

    fn status_controls(&self, tokens: &Tokens, cx: &Context<'_, Self>) -> Div {
        let online = self.active_generation(cx).is_some();
        let mut status = section();
        if !online {
            status = status.child(note("Waiting for this workspace’s host", tokens));
        }
        match &self.state {
            State::Draft | State::Created(_) => status,
            State::Rejected(reason) => status.child(flow_error(reason.clone(), tokens)),
            State::Pending(operation) => status.child(note(
                match operation {
                    Operation::Submit => "Creating agent…",
                    Operation::Check => "Checking creation status…",
                },
                tokens,
            )),
            State::Uncertain {
                reason, recovery, ..
            } => status
                .child(flow_error(reason.clone(), tokens))
                .child(Self::recovery_button(Operation::Check, online, tokens, cx))
                .when(*recovery == Recovery::SameIntent, |status| {
                    status.child(Self::recovery_button(Operation::Submit, online, tokens, cx))
                }),
            State::Partial { reason, .. } => status
                .child(flow_error(
                    format!("Agent created. Initial prompt needs attention. {reason}"),
                    tokens,
                ))
                .child(self.completed_actions(tokens, cx)),
        }
    }

    fn recovery_button(
        operation: Operation,
        online: bool,
        tokens: &Tokens,
        cx: &Context<'_, Self>,
    ) -> gpui::Stateful<Div> {
        let (id, label) = match operation {
            Operation::Check => ("paseo-agent-create-check", "Check creation status"),
            Operation::Submit => ("paseo-agent-create-retry", "Retry same creation"),
        };
        outline_button(id, label, online, tokens)
            .debug_selector(move || id.to_owned())
            .when(online, |row| {
                row.on_click(cx.listener(move |this, _, _, cx| this.recover(operation, cx)))
            })
    }

    fn completed_actions(&self, tokens: &Tokens, cx: &Context<'_, Self>) -> Div {
        let online = self.active_generation(cx).is_some();
        div()
            .flex()
            .flex_wrap()
            .gap(px(spacing::S2))
            .child(
                outline_button(
                    "paseo-agent-create-open",
                    "Open created agent",
                    online,
                    tokens,
                )
                .debug_selector(|| "paseo-agent-create-open".to_owned())
                .when(online, |row| {
                    row.on_click(cx.listener(|this, _, window, cx| this.open_created(window, cx)))
                }),
            )
            .child(
                outline_button(
                    "paseo-agent-create-reset",
                    "Start another draft",
                    true,
                    tokens,
                )
                .on_click(cx.listener(|this, _, window, cx| this.reset(window, cx))),
            )
    }
}
