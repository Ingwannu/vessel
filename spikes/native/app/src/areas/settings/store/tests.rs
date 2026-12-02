use gpui::{Modifiers, TestAppContext, VisualTestContext, px, size};
use tokio::sync::mpsc::Receiver;
use vessel_app_link::{Event, Link};
use vessel_app_view::localization::{LanguagePreference, Locale, Translator};
use vessel_app_view::prefs::{PreferenceChange, Theme};

use super::*;

fn browse(cx: &mut VisualTestContext, id: &'static str) {
    let control = cx.debug_bounds(id);
    assert!(control.is_some(), "{id} must be drawn");
    if let Some(control) = control {
        cx.simulate_click(control.center(), Modifiers::default());
        cx.run_until_parked();
    }
}

fn request(commands: &mut Receiver<Command>) -> Option<Ask> {
    std::iter::from_fn(|| commands.try_recv().ok()).find_map(|command| {
        if let Command::PreferenceStore(ask) = command {
            Some(ask)
        } else {
            None
        }
    })
}

#[gpui::test]
fn general_restore_waits_for_disk_and_preserves_the_displayed_settings_on_failure(
    cx: &mut TestAppContext,
) {
    crate::shell::language_tests::init(cx);
    let (link, mut commands) = Link::detached(32).unwrap();
    let (entity, cx) = cx.add_window_view(|window, cx| Shell::with_test_link(window, cx, link));
    cx.simulate_resize(size(px(1280.0), px(1000.0)));
    let french = LanguagePreference::from_tag("fr");
    entity.update_in(cx, |shell, window, cx| {
        shell.prefs.kept = Kept::File {
            path: "fixture".to_owned(),
        };
        shell.prefs.settings.appearance.theme = Theme::Dark;
        shell.prefs.settings.language = french;
        let words = Translator::get(Locale::from_tag("fr").unwrap()).unwrap();
        shell.apply_language(words, window, cx);
        shell.refresh_general_words();
        shell.open_settings(Some(Section::General), window, cx);
    });
    cx.run_until_parked();

    browse(cx, "settings-restore-defaults");
    assert!(request(&mut commands).is_none());
    browse(cx, "settings-restore-cancel");
    assert!(request(&mut commands).is_none());
    assert!(cx.debug_bounds("settings-restore-confirm").is_none());

    browse(cx, "settings-restore-defaults");
    browse(cx, "settings-restore-confirm");
    let Ask { ticket, action } = request(&mut commands).unwrap();
    assert!(matches!(action, Action::Restore));
    entity.update_in(cx, |shell, window, cx| {
        assert_eq!(shell.prefs.settings.appearance.theme, Theme::Dark);
        shell.prefer(&PreferenceChange::Theme(Theme::Light), window, cx);
        assert_eq!(shell.prefs.settings.appearance.theme, Theme::Dark);
        shell.command(Command::SavePrefs(Box::new(shell.prefs.clone())));
        shell.receive_test_event(
            Event::PreferenceStore(Answer {
                ticket,
                result: Err(Problem::Write),
            }),
            cx,
        );
    });
    assert!(matches!(
        commands.try_recv(),
        Ok(Command::SaveRememberedPrefs(_))
    ));
    cx.run_until_parked();
    entity.update_in(cx, |shell, _, _| {
        assert_eq!(shell.areas.settings.store.status, Some(Err(Problem::Write)));
        assert_eq!(shell.prefs.settings.appearance.theme, Theme::Dark);
        assert_eq!(shell.prefs.settings.language, french);
        assert_eq!(shell.words.locale().tag(), "fr");
    });

    browse(cx, "settings-restore-defaults");
    browse(cx, "settings-restore-confirm");
    let next = request(&mut commands).unwrap();
    entity.update_in(cx, |shell, _, cx| {
        shell.receive_test_event(
            Event::PreferenceStore(Answer {
                ticket,
                result: Err(Problem::Unavailable),
            }),
            cx,
        );
        shell.receive_test_event(
            Event::PreferenceStore(Answer {
                ticket: next.ticket,
                result: Ok(Box::default()),
            }),
            cx,
        );
    });
    cx.run_until_parked();
    entity.update_in(cx, |shell, window, cx| {
        shell.settings_back(false, window, cx);
        shell.open_settings(Some(Section::General), window, cx);
        assert_eq!(shell.areas.settings.store.status, Some(Ok(())));
        assert_eq!(shell.prefs.settings, Preferences::default());
        let expected = shell
            .language
            .prepare_saved(LanguagePreference::System)
            .unwrap();
        assert_eq!(shell.words.locale(), expected.locale());
    });
}

#[gpui::test]
fn general_import_uses_the_file_picker_and_discards_an_answer_from_a_previous_visit(
    cx: &mut TestAppContext,
) {
    crate::shell::language_tests::init(cx);
    let (link, mut commands) = Link::detached(32).unwrap();
    let (entity, cx) = cx.add_window_view(|window, cx| Shell::with_test_link(window, cx, link));
    cx.simulate_resize(size(px(1280.0), px(1000.0)));
    entity.update_in(cx, |shell, window, cx| {
        shell.open_settings(Some(Section::General), window, cx);
    });
    cx.run_until_parked();

    browse(cx, "settings-restore-defaults");
    assert!(cx.debug_bounds("settings-restore-confirm").is_none());
    assert!(request(&mut commands).is_none());
    entity.update_in(cx, |shell, _, _| {
        assert_eq!(
            shell.areas.settings.store.status,
            Some(Err(Problem::Unavailable))
        );
    });

    entity.update_in(cx, |shell, _, cx| {
        shell.prefs.kept = Kept::File {
            path: "fixture".to_owned(),
        };
        shell.refresh_general_words();
        cx.notify();
    });
    cx.run_until_parked();
    browse(cx, "settings-import-previous");
    assert!(cx.did_prompt_for_paths());
    entity.update_in(cx, |shell, window, cx| {
        shell.settings_back(false, window, cx);
        shell.open_settings(Some(Section::General), window, cx);
    });
    cx.simulate_path_prompt_response(|options| {
        assert!(options.files && !options.directories && !options.multiple);
        Some(vec!["old-visit.json".into()])
    });
    cx.run_until_parked();
    assert!(request(&mut commands).is_none());

    browse(cx, "settings-import-previous");
    cx.simulate_path_prompt_response(|_| Some(vec!["legacy-settings.json".into()]));
    cx.run_until_parked();
    let Ask { action, .. } = request(&mut commands).unwrap();
    assert!(
        matches!(action, Action::Import(ref path) if path == std::path::Path::new("legacy-settings.json"))
    );
}
