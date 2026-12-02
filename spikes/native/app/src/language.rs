//! Language selection at the host edge; changing it refreshes existing fields.
//!
//! [Decision Log]
//! - Purpose: the saved choice applies before the first frame and at once on
//!   every open screen; `VESSEL_APP_LANG` remains a checking override.
//! - Constraint: view has no I/O, while cached fields need a Window to change.
//! - Alternatives: restarting loses current work; resolving in Render parses
//!   host settings and can initialize a catalog during a frame.
//! - Choice: resolve and prepare at startup or at a preference change, then
//!   replace the shell's borrowed catalog and legacy table together.
//! - Cost: unmigrated areas still use English or Korean tables until moved.

use vessel_app_kit::reading_direction::ReadingDirection;
use vessel_app_kit::ui::{App, Context, Window};
use vessel_app_kit::{ControlNames, set_control_names};
use vessel_app_view::Lang;
use vessel_app_view::localization::{
    ENGLISH, InitError, LanguagePreference, Translator, resolve_languages,
};

use crate::shell::Shell;

/// The checking override is captured at startup. Preferred system tags are
/// read at selection events, never in Render; sys-locale uses navigator's full
/// language list on web, matching the native providers' preference order.
pub(crate) struct Language {
    checking: Option<String>,
}

impl Language {
    pub(crate) fn new() -> Self {
        Self {
            checking: std::env::var("VESSEL_APP_LANG").ok(),
        }
    }

    pub(crate) fn prepare(
        &self,
        preference: LanguagePreference,
    ) -> Result<&'static Translator, InitError> {
        Translator::get(resolve_languages(
            preference,
            sys_locale::get_locales(),
            self.checking.as_deref(),
        ))
    }

    /// Apply a persisted choice even if it cannot prepare on this client.
    /// A live choice still has to prepare successfully before it is saved.
    pub(crate) fn prepare_saved(
        &self,
        preference: LanguagePreference,
    ) -> Result<&'static Translator, InitError> {
        saved_catalog(self.prepare(preference))
    }
}

fn saved_catalog(
    selected: Result<&'static Translator, InitError>,
) -> Result<&'static Translator, InitError> {
    selected.or_else(|error| {
        tracing::warn!(%error, "using English because the saved catalog could not load");
        Translator::get(ENGLISH)
    })
}

/// Name the kit's wordless controls (the dialog's close button and the sheet
/// header's back arrow) in this catalog's words; the kit has none of its own
/// (TRACKER 782, `docs/plans/shared-control-accessibility.md`).
pub(crate) fn name_kit_controls(words: &'static Translator, cx: &mut App) {
    set_control_names(
        ControlNames {
            close: words.layout().close().into(),
            back: words.shortcuts().back().into(),
        },
        cx,
    );
}

type RefreshWords = fn(&mut Shell, &mut Window, &mut Context<'_, Shell>);

// A retained translated placeholder has one refresh method. Register it here
// so changing language never needs to navigate to or reset a cached form.
const PLACEHOLDERS: &[RefreshWords] = &[
    crate::areas::import::refresh_words,
    crate::areas::draft::refresh_words,
    |shell, window, cx| crate::areas::pair::refresh_words(shell, window, cx),
    crate::areas::board::captions::refresh_archive,
    |shell, window, cx| shell.refresh_find_words(window, cx),
    Shell::refresh_question_words,
    Shell::refresh_sessions_words,
    Shell::refresh_palette_words,
    |shell, window, cx| shell.search_words(window, cx),
    Shell::refresh_shortcut_words,
    |shell, window, cx| shell.refresh_queue_words(window, cx),
    |shell, window, cx| shell.refresh_project_words(window, cx),
    Shell::refresh_label_words,
    |shell, window, cx| shell.refresh_plugin_words(window, cx),
];

impl Shell {
    /// Direction of the active bundle, including any system or checking
    /// override. Callers opt in where they own localized words or chrome.
    pub(crate) fn reading_direction(&self) -> ReadingDirection {
        if self.words.locale().tag() == "ar" {
            ReadingDirection::RightToLeft
        } else {
            ReadingDirection::LeftToRight
        }
    }

    /// Refresh labels held by controls as well as labels read by renderers.
    /// Text typed by the person, focus, selection and the route stay intact.
    pub(crate) fn apply_language(
        &mut self,
        words: &'static Translator,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        if std::ptr::eq(self.words, words) {
            return;
        }
        self.words = words;
        self.t = Lang::from_tag(words.locale().tag()).text();
        name_kit_controls(words, cx);
        self.refresh_general_words();
        self.refresh_host_agents_words();
        crate::areas::board::captions::refresh_scope(self);
        let _changed = self.schedules_changed(cx);
        self.refresh_preference_refusal();
        crate::areas::settings::apply_composer(self, window, cx);
        for refresh in PLACEHOLDERS {
            refresh(self, window, cx);
        }
        crate::areas::pair::translate_outcomes(self);
        self.updates.translate(self.words, &mut self.notice);
        self.translate_rewind_notice();
        self.translate_fork_words();
        self.areas
            .conversation
            .list
            .changed(0..self.areas.conversation.list.rows());
        self.areas.session.entries.remeasure();
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vessel_app_view::localization::Locale;

    #[test]
    fn startup_uses_english_when_the_selected_catalog_cannot_load() {
        let words = saved_catalog(Err(InitError::MissingLocale)).unwrap();
        assert_eq!(words.locale(), ENGLISH);
        assert_eq!(words.meta().language(), "Language");

        let spanish = Locale::from_tag("es").unwrap();
        let words = saved_catalog(Translator::get(spanish)).unwrap();
        assert_eq!(words.locale(), spanish);
        assert_eq!(words.meta().language(), "Idioma");
    }
}
