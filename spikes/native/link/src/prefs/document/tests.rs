use serde_json::json;
use vessel_app_view::prefs::{
    ContentWidth, ConversationDisplay, Panel, PreferenceChange, SendKey, Theme, TurnDelivery,
};
use vessel_app_view::terminal::ScrollbackLines;

use super::super::tests::scratch;
use super::*;

fn seed(path: &Path, value: &Value) {
    fs::write(path, serde_json::to_vec(value).unwrap()).unwrap();
}

fn finish(path: &Path) {
    fs::remove_dir_all(path.parent().unwrap()).unwrap();
}

#[test]
fn legacy_app_wide_settings_are_migrated_once_and_reopen_with_preserved_fields() {
    let path = scratch("previous-settings").unwrap();
    let previous = path.with_file_name("legacy-export.json");
    seed(
        &path,
        &json!({"machine":"fixture", "future_root":{"rev":2}}),
    );
    let old = json!({
        "theme":"pureBlack", "language":"ko", "sendBehavior":"interrupt", "sendShortcut":"mod-enter",
        "uiFontSize":20, "codeFontSize":15, "contentMaxWidth":1080, "terminalScrollbackLines":32,
        "sidebarWorkspaceTrailing":"diff", "toolCallDetailLevel":"overview", "compactToolCalls":false,
        "contentFontSize":12, "sidebarRowItems":{"futureItem":true}, "future_setting":{"rev":3}
    });
    let export = json!({
        "@paseo:settings": old.to_string(),
        "@paseo:settings-migrations": {"applied":["future-migration"]},
        "@paseo:daemon-registry": [{"name":"fixture"}]
    });
    seed(&previous, &export);

    let migrated = replace(&path, &Action::Import(previous.clone())).unwrap();
    let mut reopened = Prefs::load_at(&path);
    assert_eq!(reopened.settings, *migrated);
    assert_eq!(reopened.machine.as_deref(), Some("fixture"));
    assert_eq!(migrated.appearance.theme, Theme::PureBlack);
    assert_eq!(migrated.language.tag(), "ko");
    assert_eq!(migrated.appearance.interface_size.get(), 18);
    assert_eq!(migrated.appearance.code_size.get(), 15);
    assert_eq!(migrated.appearance.content_width.points(), Some(1080));
    assert_eq!(migrated.terminal.scrollback.get(), 32);
    assert_eq!(migrated.composer.delivery, TurnDelivery::Steer);
    assert_eq!(migrated.composer.send, SendKey::ModEnter);
    let raw = read(&path).unwrap();
    assert_eq!(
        raw.pointer("/settings/appearance/conversation"),
        Some(&json!("collapse_tools"))
    );
    assert_eq!(
        raw.pointer("/settings/paseo/contentFontSize"),
        Some(&json!(18))
    );
    assert_eq!(
        raw.pointer("/settings/paseo/sidebarRowItems/futureItem"),
        Some(&json!(true))
    );
    assert_eq!(
        raw.pointer("/settings/paseo/future_setting/rev"),
        Some(&json!(3))
    );
    assert_eq!(raw.pointer("/future_root/rev"), Some(&json!(2)));
    assert_eq!(
        raw.get(legacy::MIGRATIONS),
        Some(&json!({"applied":["future-migration", "steer-default"]}))
    );
    assert!(raw.get("@paseo:daemon-registry").is_none());

    reopened
        .prefer(&PreferenceChange::Delivery(TurnDelivery::Interrupt))
        .unwrap();
    reopened.save_at(&path).unwrap();
    assert_eq!(
        Prefs::load_at(&path).settings.composer.delivery,
        TurnDelivery::Interrupt
    );
    assert_eq!(read(&previous).unwrap(), export);
    finish(&path);
}

#[test]
fn current_export_wins_and_respects_its_existing_migration_marker() {
    let path = scratch("current-export").unwrap();
    let previous = path.with_file_name("export.json");
    seed(
        &previous,
        &json!({
            "@paseo:app-settings":{"theme":"dark", "sendBehavior":"interrupt", "contentFontSize":16},
            "@paseo:settings":{"theme":"light","sendBehavior":"queue"},
            "@paseo:settings-migrations": r#"{"applied":["steer-default"]}"#
        }),
    );
    let restored = replace(&path, &Action::Import(previous)).unwrap();
    assert_eq!(restored.appearance.theme, Theme::Dark);
    assert_eq!(restored.composer.delivery, TurnDelivery::Interrupt);
    let raw = read(&path).unwrap();
    assert_eq!(
        raw.pointer("/settings/paseo/contentFontSize"),
        Some(&json!(16))
    );
    finish(&path);
}

#[test]
fn renderer_content_width_presets_and_legacy_fallbacks_survive_reopen() {
    let path = scratch("renderer-content-width").unwrap();
    let source = path.with_file_name("settings.json");
    for (current, legacy, expected, points) in [
        (
            json!("default"),
            json!(1600),
            json!("comfortable"),
            Some(820),
        ),
        (json!("wide"), json!(1600), json!("wide"), Some(1200)),
        (json!("full"), json!(1600), json!("full"), None),
        (
            json!(1500.5),
            json!(1600),
            json!({"pixels":1500}),
            Some(1500),
        ),
        (json!(false), json!(590), json!({"pixels":600}), Some(600)),
        (
            Value::Null,
            json!(50_000),
            json!({"pixels":4000}),
            Some(4000),
        ),
        (Value::Null, json!("wide"), json!("comfortable"), Some(820)),
    ] {
        seed(
            &source,
            &json!({
                "@paseo:app-settings":{
                    "contentWidth":current,
                    "contentMaxWidth":legacy
                }
            }),
        );
        let saved = replace(&path, &Action::Import(source.clone())).unwrap();
        let reopened = Prefs::load_at(&path);
        assert_eq!(
            reopened.settings.appearance.content_width,
            saved.appearance.content_width
        );
        assert_eq!(reopened.settings.appearance.content_width.points(), points);
        let raw = read(&path).unwrap();
        assert_eq!(
            raw.pointer("/settings/appearance/content_width"),
            Some(&expected)
        );
        assert!(raw.pointer("/settings/paseo/contentMaxWidth").is_none());
    }
    finish(&path);
}

#[test]
fn renderer_extensions_and_future_width_survive_edits_and_clear_on_restore() {
    let path = scratch("renderer-extension-fields").unwrap();
    let source = path.with_file_name("settings.json");
    let notifications = json!({"enabled":false,"events":{"futureEvent":true}});
    let badges = json!({"example/badge":false});
    seed(
        &source,
        &json!({
            "theme":"dark", "uiBaseFontSize":14, "contentFontSize":17,
            "contentWidth":"ultrawide", "contentMaxWidth":1450,
            "notifications":notifications, "sidebarPluginRowBadgeItems":badges
        }),
    );
    let saved = replace(&path, &Action::Import(source)).unwrap();
    assert_eq!(saved.appearance.content_width.points(), Some(1450));

    let mut reopened = Prefs::load_at(&path);
    reopened
        .prefer(&PreferenceChange::Theme(Theme::Light))
        .unwrap();
    reopened.save_at(&path).unwrap();
    let raw = read(&path).unwrap();
    assert_eq!(
        raw.pointer("/settings/paseo/notifications"),
        Some(&notifications)
    );
    assert_eq!(
        raw.pointer("/settings/paseo/sidebarPluginRowBadgeItems"),
        Some(&badges)
    );
    assert_eq!(
        raw.pointer("/settings/paseo/contentFontSize"),
        Some(&json!(17))
    );
    assert_eq!(
        raw.pointer("/settings/paseo/contentWidth"),
        Some(&json!("ultrawide"))
    );
    assert_eq!(
        Prefs::load_at(&path).settings.appearance.theme,
        Theme::Light
    );

    let defaults = replace(&path, &Action::Restore).unwrap();
    assert_eq!(defaults.appearance.content_width, ContentWidth::Comfortable);
    assert_eq!(Prefs::load_at(&path).settings, *defaults);
    assert!(read(&path).unwrap().pointer("/settings/paseo").is_none());
    finish(&path);
}

#[test]
fn a_corrupt_current_export_can_fall_back_to_its_valid_legacy_document() {
    let path = scratch("fallback-export").unwrap();
    let previous = path.with_file_name("export.json");
    seed(
        &previous,
        &json!({
            "@paseo:app-settings":"{",
            "@paseo:settings": {"theme":"light","sendBehavior":"interrupt"}
        }),
    );
    let restored = replace(&path, &Action::Import(previous)).unwrap();
    assert_eq!(restored.appearance.theme, Theme::Light);
    assert_eq!(restored.composer.delivery, TurnDelivery::Steer);
    assert_eq!(Prefs::load_at(&path).settings, *restored);
    finish(&path);
}

#[test]
fn ordinary_edits_keep_newer_values_and_only_remove_the_recognized_optional_fields() {
    let path = scratch("newer-fields").unwrap();
    seed(
        &path,
        &json!({
            "future_root": {"carry": true},
            "settings":{
                "appearance": {"theme":"future", "new_tint":{"day":3}},
                "language":"future-XX", "terminal":{"scrollback":32, "future_option":4},
                "new_section":{"units":"future"}
            }
        }),
    );
    let mut prefs = Prefs::load_at(&path);
    prefs
        .prefer(&PreferenceChange::Send(SendKey::ModEnter))
        .unwrap();
    prefs
        .prefer(&PreferenceChange::TerminalScrollback(
            ScrollbackLines::default(),
        ))
        .unwrap();
    prefs.save_at(&path).unwrap();

    let raw = read(&path).unwrap();
    assert_eq!(raw.pointer("/future_root/carry"), Some(&json!(true)));
    assert_eq!(raw.pointer("/settings/language"), Some(&json!("future-XX")));
    assert_eq!(
        raw.pointer("/settings/appearance"),
        Some(&json!({"theme":"future","new_tint":{"day":3}}))
    );
    assert_eq!(
        raw.pointer("/settings/terminal"),
        Some(&json!({"future_option":4}))
    );
    assert_eq!(
        raw.pointer("/settings/new_section/units"),
        Some(&json!("future"))
    );
    assert_eq!(Prefs::load_at(&path).settings, prefs.settings);
    finish(&path);
}

#[test]
fn restore_reopens_with_defaults_and_remembered_writes_cannot_undo_it() {
    let path = scratch("whole-restore").unwrap();
    seed(
        &path,
        &json!({
            "machine":"fixture", "last_label":"one", "@paseo:settings-migrations":{"applied":["steer-default"]},
            "settings":{
            "appearance":{"theme":"dark","conversation":"full","auto_expand_reasoning":true,"chat_outline":"hidden"},
            "composer":{"send":"mod_enter"}, "future_section":{"enabled":true}
        }
        }),
    );
    let mut stale = Prefs::load_at(&path);
    let restored = replace(&path, &Action::Restore).unwrap();
    assert_eq!(*restored, Preferences::default());
    stale.last_label = Some("two".to_owned());
    save(&path, &stale, Scope::Remembered).unwrap();

    let reopened = Prefs::load_at(&path);
    assert_eq!(reopened.settings, Preferences::default());
    assert_eq!(
        reopened.settings.appearance.conversation,
        ConversationDisplay::CollapseTurns
    );
    assert!(!reopened.settings.appearance.auto_expand_reasoning);
    assert_eq!(reopened.settings.appearance.chat_outline, Panel::Shown);
    assert_eq!(reopened.last_label.as_deref(), Some("two"));
    assert_eq!(reopened.machine.as_deref(), Some("fixture"));
    let raw = read(&path).unwrap();
    assert!(raw.pointer("/settings/future_section").is_none());
    assert!(raw.get(legacy::MIGRATIONS).is_some());
    finish(&path);
}

#[test]
fn restore_refuses_unreadable_documents_and_write_failure_preserves_reopen() {
    let path = scratch("refusal-and-failure").unwrap();
    fs::write(&path, b"unreadable").unwrap();
    assert_eq!(replace(&path, &Action::Restore), Err(Problem::ReadCurrent));
    assert!(matches!(
        Prefs::load_at(&path).kept,
        vessel_app_view::prefs::Kept::ThisLaunch { .. }
    ));
    assert_eq!(fs::read(&path).unwrap(), b"unreadable");

    let previous = json!({"settings":{"appearance":{"theme":"dark"},"language":"ko"}});
    seed(&path, &previous);
    fs::create_dir(path.with_extension("json.tmp")).unwrap();
    assert_eq!(replace(&path, &Action::Restore), Err(Problem::Write));
    assert_eq!(read(&path).unwrap(), previous);
    assert_eq!(Prefs::load_at(&path).settings.appearance.theme, Theme::Dark);
    finish(&path);
}

#[test]
fn malformed_legacy_import_leaves_current_settings_and_migration_marker_intact() {
    let path = scratch("bad-import").unwrap();
    let previous = path.with_file_name("not-an-export.json");
    let stored = json!({"settings":{"appearance":{"theme":"dark"}}});
    seed(&path, &stored);
    seed(&previous, &json!({"@paseo:settings":42}));
    assert_eq!(
        replace(&path, &Action::Import(previous)),
        Err(Problem::InvalidImport)
    );
    assert_eq!(read(&path).unwrap(), stored);
    finish(&path);
}

#[test]
fn local_changes_reopen_without_resetting_later_or_unknown_fields() {
    let path = scratch("local-change").unwrap();
    seed(
        &path,
        &json!({
            "future_root": true,
            "settings": {
                "appearance": {"theme":"future-palette","future_font":23},
                "language": "future-XX",
                "composer": {"future_input":true}
            }
        }),
    );
    let theme = apply_change(&path, &PreferenceChange::Theme(Theme::Midnight)).unwrap();
    assert_eq!(theme.appearance.theme, Theme::Midnight);
    assert_eq!(theme.language.tag(), "system");
    let send = apply_change(&path, &PreferenceChange::Send(SendKey::ModEnter)).unwrap();
    assert_eq!(send.appearance.theme, Theme::Midnight);
    assert_eq!(send.composer.send, SendKey::ModEnter);

    let reopened = Prefs::load_at(&path);
    assert_eq!(reopened.settings, send);
    let raw = read(&path).unwrap();
    assert_eq!(raw.pointer("/future_root"), Some(&json!(true)));
    assert_eq!(raw.pointer("/settings/language"), Some(&json!("future-XX")));
    assert_eq!(
        raw.pointer("/settings/appearance/future_font"),
        Some(&json!(23))
    );
    assert_eq!(
        raw.pointer("/settings/composer/future_input"),
        Some(&json!(true))
    );
    finish(&path);
}
