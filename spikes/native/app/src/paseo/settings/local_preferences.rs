//! Shared per-user desktop settings. These survive a host remount and are
//! available before the first host connects. The existing local preferences
//! document stays authoritative; a completed private write precedes the live
//! update so the visible choice agrees with the next launch.

use gpui::{App, Context, Global, Window, WindowAppearance};
use tokio::runtime::Handle;
use vessel_app_link::Prefs;
use vessel_app_view::{
    localization::Translator,
    prefs::{Appearance, PreferenceChange, Preferences, Theme},
};

use crate::language::{Language, name_kit_controls};

pub(super) mod draw;
pub(super) use draw::Choice;

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum SaveState {
    #[default]
    Idle,
    Saving,
    Saved,
    WriteFailed,
    LanguageUnavailable,
}

#[derive(Clone)]
pub(in crate::paseo) struct LocalPreferences {
    preferences: Preferences,
    words: Option<&'static Translator>,
    save: SaveState,
}

impl Global for LocalPreferences {}

/// Load the user's file before the root's first frame. A Settings mount may
/// call this too, so development shells can enter Settings independently.
pub(in crate::paseo) fn install(window: &Window, cx: &mut App) {
    if cx.try_global::<LocalPreferences>().is_some() {
        return;
    }
    let preferences = Prefs::load().settings;
    let words = Language::new().prepare_saved(preferences.language).ok();
    let appearance = preferences.appearance;
    cx.set_global(LocalPreferences {
        preferences,
        words,
        save: SaveState::Idle,
    });
    apply_presentation(appearance, words, window.appearance(), cx);
}

pub(in crate::paseo) fn preferences(cx: &App) -> Option<&Preferences> {
    cx.try_global::<LocalPreferences>()
        .map(|state| &state.preferences)
}

pub(in crate::paseo) fn words(cx: &App) -> Option<&'static Translator> {
    cx.try_global::<LocalPreferences>()
        .and_then(|state| state.words)
}

pub(in crate::paseo) const fn primary_key() -> &'static str {
    if cfg!(target_os = "macos") {
        "⌘"
    } else {
        "Ctrl"
    }
}

/// The shell calls this on system appearance changes. Fixed user palettes
/// and the explicit checking override resolve independently of that event.
pub(in crate::paseo) fn apply_palette(appearance: WindowAppearance, cx: &mut App) {
    let theme = preferences(cx).map_or_else(Theme::default, |prefs| prefs.appearance.theme);
    let theme = match std::env::var("VESSEL_APP_THEME").as_deref() {
        Ok("light") => Theme::Light,
        Ok("dark") => Theme::Dark,
        Ok(_) | Err(_) => theme,
    };
    crate::areas::settings::theme::apply(theme, appearance, cx);
}

fn apply_presentation(
    appearance: Appearance,
    words: Option<&'static Translator>,
    window_appearance: WindowAppearance,
    cx: &mut App,
) {
    apply_palette(window_appearance, cx);
    vessel_app_kit::set_text_sizes(
        cx,
        appearance.interface_size.get(),
        appearance.code_size.get(),
    );
    crate::motion::animations(appearance.animations.on(), cx);
    if let Some(words) = words {
        name_kit_controls(words, cx);
    }
    cx.refresh_windows();
}

/// Share the desktop writer and publish its receipt even if the initiating
/// view is unmounted. Daemon state does not participate in this operation.
pub(in crate::paseo) fn request_change<V: 'static>(
    change: PreferenceChange,
    runtime: &Handle,
    cx: &mut Context<'_, V>,
) {
    let Some(mut state) = cx.try_global::<LocalPreferences>().cloned() else {
        return;
    };
    if state.save == SaveState::Saving {
        return;
    }
    if let PreferenceChange::Language(language) = &change
        && Language::new().prepare(*language).is_err()
    {
        state.save = SaveState::LanguageUnavailable;
        cx.set_global(state);
        cx.refresh_windows();
        return;
    }

    state.save = SaveState::Saving;
    cx.set_global(state.clone());
    cx.refresh_windows();
    let job = runtime.spawn_blocking(move || Prefs::save_change(&change));
    // The save belongs to the local app. It may settle while switching to
    // another host has already dropped the Settings view that started it.
    cx.spawn(async move |_, cx| {
        let result = job.await;
        cx.update(|cx| {
            if let Ok(Ok(preferences)) = result {
                saved(preferences, cx);
            } else {
                state.save = SaveState::WriteFailed;
                cx.set_global(state);
                cx.refresh_windows();
            }
        });
    })
    .detach();
}

fn saved(preferences: Preferences, cx: &mut App) {
    let appearance = preferences.appearance;
    let words = Language::new().prepare_saved(preferences.language).ok();
    cx.set_global(LocalPreferences {
        preferences,
        words,
        save: SaveState::Saved,
    });
    apply_presentation(appearance, words, cx.window_appearance(), cx);
}
