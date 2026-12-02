//! Device-local preference controls, kept above the selected host's settings.

use gpui::{Context, Div, ElementId, SharedString, div, prelude::*, px};
use vessel_app_kit::{
    ButtonKind, ButtonState, ControlSizing, Tokens, Type, TypeExt as _, button_with_kind_at,
    settings, theme::spacing,
};
use vessel_app_view::{
    localization::{LanguagePreference, Number, Translator},
    prefs::{
        Animations, CodeSize, ContentWidth, InterfaceSize, PreferenceChange, SendKey, Theme,
        send_key_label,
    },
};

use super::{LocalPreferences, SaveState, primary_key, request_change};
use crate::paseo::settings::SettingsView;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::paseo::settings) enum Choice {
    Theme,
    Language,
    InterfaceSize,
    CodeSize,
    ChatWidth,
    SendKey,
}

struct OptionRow {
    choice: Choice,
    title: &'static str,
    value: String,
    options: Vec<(String, PreferenceChange, bool)>,
}

impl OptionRow {
    fn new<T: Copy + PartialEq>(
        choice: Choice,
        title: &'static str,
        current: T,
        values: impl IntoIterator<Item = T>,
        label: impl Fn(T) -> String,
        change: impl Fn(T) -> PreferenceChange,
    ) -> Self {
        Self {
            choice,
            title,
            value: label(current),
            options: values
                .into_iter()
                .map(|value| (label(value), change(value), value == current))
                .collect(),
        }
    }
}

pub(in crate::paseo::settings) fn render(
    view: &SettingsView,
    tokens: &Tokens,
    compact: bool,
    cx: &mut Context<'_, SettingsView>,
) -> Div {
    let Some(state) = cx.try_global::<LocalPreferences>() else {
        return div();
    };
    let Some(words) = state.words else {
        return settings::section(
            "App preferences",
            settings::card(tokens).child(settings::row(
                "The interface language could not be loaded.",
                None,
                None,
                true,
                tokens,
            )),
            tokens,
        );
    };

    let save_state = state.save;
    let rows = appearance_rows(state, words);
    let send = state.preferences.composer.send;
    let send_row = OptionRow::new(
        Choice::SendKey,
        words.general().send_shortcut(),
        send,
        SendKey::ALL,
        |choice| send_key_label(choice, primary_key()),
        PreferenceChange::Send,
    );
    let animations = state.preferences.appearance.animations;
    let labels = words.appearance();
    let surface = Surface {
        tokens,
        compact,
        writing: save_state == SaveState::Saving,
    };
    let mut card = settings::card(tokens);
    for (index, row) in rows
        .into_iter()
        .chain(std::iter::once(send_row))
        .enumerate()
    {
        card = card.child(surface.option_row(row, view, index == 0, cx));
    }
    let motion = surface.motion(
        animations,
        labels.animations(),
        labels.animations_note(),
        cx,
    );
    card = card.child(motion);
    settings::section(
        format!(
            "{} · {}",
            words.settings_frame().app_group(),
            words.general().preferences()
        ),
        card,
        tokens,
    )
    .children(feedback(save_state, words, tokens))
}

fn appearance_rows(state: &LocalPreferences, words: &'static Translator) -> [OptionRow; 5] {
    let settings = &state.preferences;
    let appearance = settings.appearance;
    let labels = words.appearance();
    [
        OptionRow::new(
            Choice::Theme,
            labels.theme(),
            appearance.theme,
            Theme::ALL,
            |theme| theme.label(words).to_owned(),
            PreferenceChange::Theme,
        ),
        OptionRow::new(
            Choice::Language,
            words.meta().language(),
            settings.language,
            LanguagePreference::choices(),
            |language| language.label(words).to_owned(),
            PreferenceChange::Language,
        ),
        OptionRow::new(
            Choice::InterfaceSize,
            labels.interface_size(),
            appearance.interface_size,
            InterfaceSize::all(),
            |size| pixel_label(u16::from(size.get()), words),
            PreferenceChange::InterfaceSize,
        ),
        OptionRow::new(
            Choice::CodeSize,
            labels.code_size(),
            appearance.code_size,
            CodeSize::all(),
            |size| pixel_label(u16::from(size.get()), words),
            PreferenceChange::CodeSize,
        ),
        OptionRow::new(
            Choice::ChatWidth,
            labels.content_width(),
            appearance.content_width,
            ContentWidth::ALL,
            |width| width_label(width, words),
            PreferenceChange::ContentWidth,
        ),
    ]
}

fn pixel_label(size: u16, words: &Translator) -> String {
    words
        .appearance()
        .pixels(Number::count(size.into()))
        .unwrap_or_else(|_| format!("{size} px"))
}

fn width_label(width: ContentWidth, words: &Translator) -> String {
    let label = words.appearance();
    match width {
        ContentWidth::Comfortable => label.comfortable().to_owned(),
        ContentWidth::Wide => label.wide().to_owned(),
        ContentWidth::Full => label.full().to_owned(),
        ContentWidth::Pixels(size) => pixel_label(size.get(), words),
    }
}

fn feedback(state: SaveState, words: &Translator, tokens: &Tokens) -> Option<Div> {
    let labels = words.general();
    let (text, color) = match state {
        SaveState::Idle => return None,
        SaveState::Saving => (labels.app_settings_saving(), tokens.text_secondary),
        SaveState::Saved => (labels.app_settings_saved(), tokens.text_secondary),
        SaveState::WriteFailed => (labels.app_settings_write_failed(), tokens.danger),
        SaveState::LanguageUnavailable => (labels.app_settings_unavailable(), tokens.danger),
    };
    Some(
        div()
            .type_(Type::Meta)
            .text_color(color)
            .child(text.to_owned()),
    )
}

struct Surface<'a> {
    tokens: &'a Tokens,
    compact: bool,
    writing: bool,
}

impl Surface<'_> {
    fn option_row(
        &self,
        row: OptionRow,
        view: &SettingsView,
        first: bool,
        cx: &mut Context<'_, SettingsView>,
    ) -> Div {
        let choice = row.choice;
        let opened = view.local_choice == Some(choice);
        let trigger = button_with_kind_at(
            element_id(choice, "current"),
            row.value.clone(),
            ButtonKind::Secondary,
            self.button_state(false),
            ControlSizing::from_compact(self.compact),
            self.tokens,
        )
        .aria_label(format!("{} · {}", row.title, row.value))
        .focusable()
        .tab_stop(!self.writing)
        .when(!self.writing, |button| {
            button.on_click(cx.listener(move |view, _, _, cx| {
                view.local_choice = (!opened).then_some(choice);
                cx.notify();
            }))
        });
        let control = settings::row_at(
            row.title,
            None,
            None,
            Some(trigger.into_any_element()),
            first,
            self.compact,
            self.tokens,
        );
        let mut body = div().child(control);
        if opened {
            let choices = div()
                .flex()
                .flex_wrap()
                .gap(px(spacing::S2))
                .p(px(spacing::S4))
                .children(row.options.into_iter().enumerate().map(
                    |(index, (label, change, current))| {
                        self.option(choice, index, label, change, current, cx)
                    },
                ));
            body = body.child(choices);
        }
        body
    }

    fn button_state(&self, current: bool) -> ButtonState {
        if self.writing || current {
            ButtonState::Disabled
        } else {
            ButtonState::Enabled
        }
    }

    fn option(
        &self,
        choice: Choice,
        index: usize,
        label: String,
        change: PreferenceChange,
        current: bool,
        cx: &mut Context<'_, SettingsView>,
    ) -> Div {
        let enabled = !self.writing && !current;
        let button = button_with_kind_at(
            element_id(choice, &index.to_string()),
            label,
            if current {
                ButtonKind::Primary
            } else {
                ButtonKind::Secondary
            },
            self.button_state(current),
            ControlSizing::from_compact(self.compact),
            self.tokens,
        )
        .focusable()
        .tab_stop(enabled)
        .when(enabled, |button| {
            button.on_click(cx.listener(move |view, _, _, cx| {
                view.local_choice = None;
                request_change(change.clone(), &view.page.runtime, cx);
                cx.notify();
            }))
        });
        div().child(button)
    }

    fn motion(
        &self,
        animations: Animations,
        label: &'static str,
        hint: &'static str,
        cx: &mut Context<'_, SettingsView>,
    ) -> Div {
        let on = animations.on();
        let toggle = settings::switch(
            "paseo-local-animations",
            on,
            !self.writing,
            self.compact,
            0,
            self.tokens,
        )
        .role(gpui::Role::CheckBox)
        .aria_label(label)
        .aria_toggled(if on {
            gpui::Toggled::True
        } else {
            gpui::Toggled::False
        })
        .when(!self.writing, |switch| {
            switch.on_click(cx.listener(move |view, _, _, cx| {
                let next = if on { Animations::Off } else { Animations::On };
                request_change(PreferenceChange::Animations(next), &view.page.runtime, cx);
            }))
        });
        settings::row_at(
            label,
            Some(hint.into()),
            None,
            Some(toggle.into_any_element()),
            false,
            self.compact,
            self.tokens,
        )
    }
}

fn element_id(choice: Choice, suffix: &str) -> ElementId {
    let key = match choice {
        Choice::Theme => "theme",
        Choice::Language => "language",
        Choice::InterfaceSize => "interface-size",
        Choice::CodeSize => "code-size",
        Choice::ChatWidth => "chat-width",
        Choice::SendKey => "send-key",
    };
    ElementId::Name(SharedString::from(format!("paseo-local-{key}-{suffix}")))
}
