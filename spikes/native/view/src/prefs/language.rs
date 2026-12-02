//! The language row's choices share the embedded registry with resolution.
//!
//! [Decision Log]
//! - Purpose: a contributor adds a folder without adding a Rust chooser arm.
//! - Constraint: the pseudo locale is only a checking override; unknown stored
//!   tags must not make an otherwise readable preferences file unreadable.
//! - Choice: use the registry's validated `LanguagePreference`, System first,
//!   and the active catalog's label with both names when they differ.
//! - Cost: a removed or unknown language follows System on the next launch.

use crate::localization::{LANGUAGES, LanguagePreference, Translator};

impl LanguagePreference {
    /// The chooser's order. Pseudo is deliberately absent from LANGUAGES.
    pub fn choices() -> impl Iterator<Item = Self> {
        std::iter::once(Self::System)
            .chain(LANGUAGES.iter().map(|locale| Self::from_tag(locale.tag())))
    }

    /// System uses the active catalog. Other choices keep their native name
    /// and add the name in the current language when it differs.
    #[must_use]
    pub fn label(self, words: &Translator) -> &str {
        let labels = words.language_choice();
        match self.tag() {
            "system" => words.meta().system(),
            "ar" => labels.ar(),
            "en" => labels.en(),
            "es" => labels.es(),
            "fr" => labels.fr(),
            "ja" => labels.ja(),
            "ko" => labels.ko(),
            "pt-BR" => labels.pt_br(),
            "ru" => labels.ru(),
            "zh-CN" => labels.zh_cn(),
            _ => crate::localization::resolve_language(self, None, None).native_name(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::localization::{ENGLISH, Locale};
    use crate::prefs::{PreferenceChange, Preferences, SendKey, Theme};

    #[test]
    fn choices_have_system_first_then_every_ordinary_native_name() {
        let en = Translator::get(ENGLISH).unwrap();
        let ko = Translator::get(Locale::from_tag("ko").unwrap()).unwrap();
        let choices: Vec<_> = LanguagePreference::choices().collect();
        assert_eq!(choices.first(), Some(&LanguagePreference::System));
        assert_eq!(choices.len(), LANGUAGES.len() + 1);
        assert_eq!(choices[0].label(en), "System");
        assert_eq!(choices[0].label(ko), "시스템");
        for (choice, locale) in choices.iter().skip(1).zip(LANGUAGES) {
            let words = Translator::get(*locale).unwrap();
            assert_eq!(choice.tag(), locale.tag());
            assert_eq!(choice.label(words), locale.native_name());
            assert_ne!(choice.tag(), "en-XA");
        }
        let french = LanguagePreference::from_tag("fr");
        assert_eq!(french.label(en), "Français - French");
        assert_eq!(french.label(ko), "Français - 프랑스어");
        assert_eq!(
            LanguagePreference::from_tag("es").label(en),
            "Español - Spanish"
        );
    }

    #[test]
    fn pinned_nine_languages_are_selectable_and_persist_their_canonical_tags() {
        let expected = [
            "system", "ar", "en", "es", "fr", "ja", "ko", "pt-BR", "ru", "zh-CN",
        ];
        assert!(
            LanguagePreference::choices()
                .map(LanguagePreference::tag)
                .eq(expected)
        );
        for (choice, tag) in LanguagePreference::choices().zip(expected) {
            let stored = serde_json::to_string(&choice).unwrap();
            assert_eq!(stored, format!("\"{tag}\""));
            assert_eq!(
                serde_json::from_str::<LanguagePreference>(&stored).unwrap(),
                choice
            );
        }
    }

    #[test]
    fn stored_language_round_trips_without_changing_other_preferences() {
        let old: Preferences = serde_json::from_str(
            r#"{"appearance":{"theme":"dark"},"composer":{"send":"mod_enter"}}"#,
        )
        .unwrap();
        assert_eq!(old.language, LanguagePreference::System);
        let language = LanguagePreference::from_tag("ko");
        let changed = old.changed(&PreferenceChange::Language(language)).unwrap();
        assert_eq!(changed.language, language);
        assert_eq!(changed.appearance.theme, Theme::Dark);
        assert_eq!(changed.composer.send, SendKey::ModEnter);
        assert_eq!(old.language, LanguagePreference::System);
        let stored = serde_json::to_string(&changed).unwrap();
        assert_eq!(
            serde_json::from_str::<Preferences>(&stored).unwrap(),
            changed
        );
    }

    #[test]
    fn unknown_removed_and_checking_tags_keep_the_rest_of_the_file() {
        for language in ["missing-ZZ", "en-XA", "", "system"] {
            let stored = serde_json::json!({
                "language": language,
                "appearance": {"theme": "dark"},
                "composer": {"send": "mod_enter"},
            });
            let prefs: Preferences = serde_json::from_value(stored).unwrap();
            assert_eq!(prefs.language, LanguagePreference::System);
            assert_eq!(prefs.appearance.theme, Theme::Dark);
            assert_eq!(prefs.composer.send, SendKey::ModEnter);
        }
        for malformed in [
            serde_json::json!(42),
            serde_json::json!(null),
            serde_json::json!({}),
        ] {
            let prefs: Preferences = serde_json::from_value(serde_json::json!({
                "language": malformed, "appearance": {"theme": "dark"},
            }))
            .unwrap();
            assert_eq!(prefs.language, LanguagePreference::System);
            assert_eq!(prefs.appearance.theme, Theme::Dark);
        }
    }
}

#[cfg(test)]
#[test]
fn arabic_language_options_keep_mixed_native_names_in_isolated_runs() {
    use crate::localization::{Locale, Translator};
    let arabic = Translator::get(Locale::from_tag("ar").unwrap()).unwrap();
    assert_eq!(
        LanguagePreference::from_tag("en").label(arabic),
        "\u{200f}\u{2066}English\u{2069} - الإنجليزية"
    );
    assert_eq!(LanguagePreference::from_tag("ar").label(arabic), "العربية");
}
