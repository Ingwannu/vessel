//! Complete sentences, not substring assertions: the catalog is an app API.

use super::*;

#[test]
fn initialized_plain_values_are_borrowed_from_one_cache() {
    for locale in LANGUAGES.iter().copied().chain([PSEUDO]) {
        let first = Translator::get(locale).unwrap();
        let again = Translator::get(locale).unwrap();
        assert!(std::ptr::eq(first, again));
        let value = first.meta().language();
        for _ in 0..10_000 {
            assert!(std::ptr::eq(value, first.meta().language()));
        }
    }
}

#[test]
fn english_and_korean_whole_sentences() {
    let en = Translator::get(ENGLISH).unwrap();
    let ko = Translator::get(resolve_language(
        LanguagePreference::System,
        Some("ko"),
        None,
    ))
    .unwrap();
    assert_eq!(en.meta().language(), "Language");
    assert_eq!(ko.meta().language(), "언어");
    assert_eq!(
        en.examples().welcome("민수").unwrap(),
        "Welcome, \u{2068}민수\u{2069}."
    );
    assert_eq!(
        ko.examples().welcome("민수").unwrap(),
        "\u{2068}민수\u{2069}님, 환영합니다."
    );
    for (count, english, korean) in [
        (
            0,
            "\u{2068}0\u{2069} live sessions",
            "실행 중인 세션 \u{2068}0\u{2069}개",
        ),
        (
            1,
            "\u{2068}1\u{2069} live session",
            "실행 중인 세션 \u{2068}1\u{2069}개",
        ),
        (
            2,
            "\u{2068}2\u{2069} live sessions",
            "실행 중인 세션 \u{2068}2\u{2069}개",
        ),
    ] {
        assert_eq!(
            en.examples().sessions(Number::count(count)).unwrap(),
            english
        );
        assert_eq!(
            ko.examples().sessions(Number::count(count)).unwrap(),
            korean
        );
    }
    for (state, english, korean) in [
        (
            ExamplesStateState::Connecting,
            "Connecting to your machine.",
            "머신에 연결하고 있습니다.",
        ),
        (
            ExamplesStateState::Ready,
            "Your machine is ready.",
            "머신이 준비되었습니다.",
        ),
    ] {
        assert_eq!(en.examples().state(state).unwrap(), english);
        assert_eq!(ko.examples().state(state).unwrap(), korean);
    }
    assert_eq!(
        en.examples()
            .ago(Number::count(1), ExamplesAgoUnit::Minute)
            .unwrap(),
        "\u{2068}1\u{2069} minute ago"
    );
    assert_eq!(
        en.examples()
            .ago(Number::count(2), ExamplesAgoUnit::Hour)
            .unwrap(),
        "\u{2068}2\u{2069} hours ago"
    );
    assert_eq!(
        ko.examples()
            .ago(Number::count(1), ExamplesAgoUnit::Minute)
            .unwrap(),
        "\u{2068}1\u{2069}분 전"
    );
    assert_eq!(
        ko.examples()
            .ago(Number::count(2), ExamplesAgoUnit::Hour)
            .unwrap(),
        "\u{2068}2\u{2069}시간 전"
    );
    assert_eq!(
        en.examples().remove("서버").unwrap(),
        "Remove \u{2068}서버\u{2069}."
    );
    assert_eq!(
        ko.examples().remove("서버").unwrap(),
        "\u{2068}서버\u{2069}\u{2068}를\u{2069} 삭제하세요."
    );
    assert_eq!(
        ko.examples().remove("서울").unwrap(),
        "\u{2068}서울\u{2069}\u{2068}을\u{2069} 삭제하세요."
    );
}

#[test]
fn plural_rules_belong_to_the_translated_language() {
    let source = "count = { $count ->\n [one] one\n [few] few\n [many] many\n *[other] other\n}";
    let russian = runtime::fixture("ru", source).unwrap();
    let english = runtime::fixture("en", source).unwrap();
    for (count, russian_form, english_form) in [
        (1, "one", "one"),
        (2, "few", "other"),
        (5, "many", "other"),
        (21, "one", "other"),
    ] {
        let mut args = FluentArgs::new();
        args.set("count", count);
        assert_eq!(
            resolve(&russian, &english, "count", Some(&args)).unwrap(),
            russian_form
        );
        assert_eq!(
            resolve(&english, &english, "count", Some(&args)).unwrap(),
            english_form
        );
    }
}

#[test]
fn a_partial_fixture_uses_its_messages_and_english_plural_fallback() {
    let partial = fixture::bundle("ja");
    let english = fixture::bundle("en");
    assert_eq!(
        resolve(&partial, &english, "meta-name", None).unwrap(),
        "日本語"
    );
    assert_eq!(
        resolve(&partial, &english, "meta-language", None).unwrap(),
        "言語"
    );
    let mut args = FluentArgs::new();
    args.set("name", "서울");
    assert_eq!(
        resolve(&partial, &english, "meta-welcome", Some(&args)).unwrap(),
        "Welcome, \u{2068}서울\u{2069}."
    );
    for (count, expected) in [(1, "one session"), (2, "many sessions")] {
        let mut args = FluentArgs::new();
        args.set("count", count);
        assert_eq!(
            resolve(&partial, &english, "meta-sessions", Some(&args)).unwrap(),
            expected
        );
    }
}

#[test]
fn released_catalogs_are_complete() {
    assert!(LANGUAGES.iter().all(|locale| locale.is_complete()));
}

#[test]
fn draft_and_session_captions_interpolate_the_same_live_send_chord() {
    let words = Translator::get(Locale::from_tag("ja").unwrap()).unwrap();
    let composer = words.composer_shell();
    assert_eq!(composer.draft_welcome(), "何に取り組みますか？");
    assert_eq!(composer.draft_home(), "ホームフォルダー");
    assert_eq!(
        composer.draft_placeholder("Ctrl+Enter").unwrap(),
        "エージェントに何をさせますか？（開始：\u{2068}Ctrl+Enter\u{2069}）"
    );
    assert_eq!(
        composer.session_placeholder("Ctrl+Enter").unwrap(),
        "エージェントに依頼…（送信：\u{2068}Ctrl+Enter\u{2069}）"
    );
}

#[test]
fn spanish_system_choice_formats_placeholders_plurals_and_numbers() {
    let locale = resolve_languages(
        LanguagePreference::System,
        ["zh-TW", "es_MX.UTF-8", "ko-KR"],
        None,
    );
    assert_eq!(locale.tag(), "es");
    assert!(locale.is_complete());
    let words = Translator::get(locale).unwrap();
    assert_eq!(words.meta().name(), "Español");
    assert_eq!(words.meta().system(), "Sistema");
    assert_eq!(
        words.general().setup_reopen(),
        "Volver a mostrar la configuración"
    );
    assert_eq!(
        words.examples().welcome("demo").unwrap(),
        "Hola, \u{2068}demo\u{2069}."
    );
    for (count, expected) in [
        (0, "\u{2068}0\u{2069} sesiones activas"),
        (1, "\u{2068}1\u{2069} sesión activa"),
        (2, "\u{2068}2\u{2069} sesiones activas"),
    ] {
        assert_eq!(
            words.examples().sessions(Number::count(count)).unwrap(),
            expected
        );
    }
    assert_eq!(
        words
            .usage()
            .amount(Number::decimal(1234.5).unwrap())
            .unwrap(),
        "1.234,5"
    );
}

#[test]
fn french_system_choice_uses_french_plurals_and_grouping() {
    let locale = resolve_languages(
        LanguagePreference::System,
        ["pt-PT", "fr_CA.UTF-8", "en-CA"],
        None,
    );
    assert_eq!(locale.tag(), "fr");
    let words = Translator::get(locale).unwrap();
    assert_eq!(words.meta().language(), "Langue");
    assert_eq!(
        words.general().restore_defaults(),
        "Rétablir les valeurs par défaut"
    );
    for (count, expected) in [
        (0, "\u{2068}0\u{2069} session active"),
        (1, "\u{2068}1\u{2069} session active"),
        (2, "\u{2068}2\u{2069} sessions actives"),
    ] {
        assert_eq!(
            words.examples().sessions(Number::count(count)).unwrap(),
            expected
        );
    }
    assert_eq!(
        words
            .usage()
            .amount(Number::decimal(1234.5).unwrap())
            .unwrap(),
        "1\u{202f}234,5"
    );
}

#[test]
fn brazilian_portuguese_keeps_its_regional_system_and_saved_choice() {
    let portuguese = Locale::from_tag("pt-BR").unwrap();
    for tag in ["pt", "pt-BR", "PT_br.UTF-8"] {
        assert_eq!(
            resolve_languages(LanguagePreference::System, [tag], None),
            portuguese
        );
    }
    assert_eq!(
        resolve_languages(LanguagePreference::System, ["pt-PT", "en-CA"], None),
        ENGLISH
    );
    let explicit = LanguagePreference::from_tag("pt-BR");
    assert_eq!(
        resolve_languages(explicit, ["es-MX", "en-CA"], None),
        portuguese
    );
    let stored = serde_json::to_string(&explicit).unwrap();
    assert_eq!(stored, "\"pt-BR\"");
    assert_eq!(
        serde_json::from_str::<LanguagePreference>(&stored).unwrap(),
        explicit
    );
    let words = Translator::get(portuguese).unwrap();
    assert_eq!(words.meta().name(), "Português brasileiro");
    assert_eq!(words.general().restore_defaults(), "Restaurar padrões");
    for (count, expected) in [
        (1, "\u{2068}1\u{2069} sessão ativa"),
        (2, "\u{2068}2\u{2069} sessões ativas"),
    ] {
        assert_eq!(
            words.examples().sessions(Number::count(count)).unwrap(),
            expected
        );
    }
}

#[test]
fn japanese_counts_do_not_require_the_english_plural_branches() {
    let locale = resolve_languages(LanguagePreference::System, ["ja-JP", "en-US"], None);
    assert_eq!(locale.tag(), "ja");
    let words = Translator::get(locale).unwrap();
    assert_eq!(words.meta().language(), "言語");
    assert_eq!(words.general().restore_defaults(), "初期設定に戻す");
    for count in [0, 1, 2] {
        assert_eq!(
            words.examples().sessions(Number::count(count)).unwrap(),
            format!("実行中のセッション \u{2068}{count}\u{2069} 件")
        );
    }
    let day = Date::Day(chrono::NaiveDate::from_ymd_opt(2026, 11, 13).unwrap());
    assert_eq!(
        words.examples().date(&day).unwrap(),
        "ペアリング日：\u{2068}2026年11月13日（金）\u{2069}"
    );
}

#[test]
fn simplified_chinese_reopens_canonical_tag_and_skips_traditional_chinese() {
    let simplified = Locale::from_tag("zh-CN").unwrap();
    for tag in ["zh", "ZH_cn.UTF-8", "zh-Hans", "zh-Hans-SG"] {
        assert_eq!(
            resolve_languages(LanguagePreference::System, [tag], None),
            simplified
        );
    }
    assert_eq!(
        resolve_languages(
            LanguagePreference::System,
            ["zh-TW", "zh-Hant", "ja-JP"],
            None
        )
        .tag(),
        "ja"
    );
    let explicit: LanguagePreference = serde_json::from_str("\"zh-CN\"").unwrap();
    assert_eq!(resolve_languages(explicit, ["ko-KR"], None), simplified);
    let words = Translator::get(simplified).unwrap();
    assert_eq!(words.general().restore_defaults(), "恢复默认设置");
    assert_eq!(
        words.examples().sessions(Number::count(2)).unwrap(),
        "\u{2068}2\u{2069} 个活动会话"
    );
}

#[test]
fn russian_uses_the_saved_catalog_and_each_cardinal_form() {
    let words = Translator::get(resolve_languages(
        LanguagePreference::from_tag("ru"),
        ["en-CA"],
        None,
    ))
    .unwrap();
    assert_eq!(words.locale().tag(), "ru");
    assert_eq!(words.meta().language(), "Язык");
    for (count, suffix) in [
        (0, "активных сессий"),
        (1, "активная сессия"),
        (2, "активные сессии"),
        (5, "активных сессий"),
        (21, "активная сессия"),
    ] {
        assert_eq!(
            words.examples().sessions(Number::count(count)).unwrap(),
            format!("\u{2068}{count}\u{2069} {suffix}")
        );
    }
    assert_eq!(
        words
            .examples()
            .sessions(Number::decimal(2.5).unwrap())
            .unwrap(),
        "\u{2068}2,5\u{2069} активной сессии"
    );
}

#[test]
fn arabic_keeps_dual_forms_arabic_digits_and_direction_isolates() {
    let locale = resolve_languages(LanguagePreference::System, ["ar-EG", "en"], None);
    assert_eq!(locale.tag(), "ar");
    let words = Translator::get(locale).unwrap();
    assert_eq!(words.meta().language(), "اللغة");
    assert_eq!(
        words.general().restore_defaults(),
        "استعادة الإعدادات الافتراضية"
    );
    for (count, expected) in [
        (0, "لا توجد جلسات نشطة"),
        (1, "جلسة نشطة واحدة"),
        (2, "جلستان نشطتان"),
        (3, "\u{2068}٣\u{2069} جلسات نشطة"),
        (11, "\u{2068}١١\u{2069} جلسة نشطة"),
        (100, "\u{2068}١٠٠\u{2069} جلسة نشطة"),
    ] {
        assert_eq!(
            words.examples().sessions(Number::count(count)).unwrap(),
            expected
        );
    }
    assert_eq!(
        words.examples().welcome("demo").unwrap(),
        "مرحبًا، \u{2068}demo\u{2069}."
    );
    assert_eq!(
        words
            .usage()
            .amount(Number::decimal(1234.5).unwrap())
            .unwrap(),
        "١٬٢٣٤٫٥"
    );
}

#[test]
fn a_new_english_message_falls_back_without_losing_the_spanish_bundle() {
    let spanish = runtime::fixture("es", "language = Idioma").unwrap();
    let english = runtime::fixture(
        "en",
        "language = Language\nstatus = { $count ->\n [one] one session\n *[other] many sessions\n}",
    )
    .unwrap();
    for (count, expected) in [(1, "one session"), (2, "many sessions")] {
        let mut args = FluentArgs::new();
        args.set("count", count);
        assert_eq!(
            resolve(&spanish, &english, "status", Some(&args)).unwrap(),
            expected
        );
    }
    assert_eq!(
        resolve(&spanish, &english, "language", None).unwrap(),
        "Idioma"
    );
}

#[test]
fn broken_messages_retain_defensive_english_fallback() {
    let partial = runtime::fixture("ru", "hello = Привет\nbroken = { $unknown }").unwrap();
    let english = runtime::fixture(
        "en",
        "hello = Hello\nbroken = Still works\nmissing = English fallback\ncount = { $count ->\n [one] one session\n *[other] many sessions\n}",
    ).unwrap();
    assert_eq!(
        resolve(&partial, &english, "hello", None).unwrap(),
        "Привет"
    );
    assert_eq!(
        resolve(&partial, &english, "missing", None).unwrap(),
        "English fallback"
    );
    assert_eq!(
        resolve(&partial, &english, "broken", None).unwrap(),
        "Still works"
    );
    let mut args = FluentArgs::new();
    args.set("count", 21);
    assert_eq!(
        resolve(&partial, &english, "count", Some(&args)).unwrap(),
        "many sessions"
    );
    assert!(resolve(&partial, &english, "absent", None).is_err());
}

#[test]
fn particles_cover_hangul_digits_latin_and_empty_values() {
    let rows = [
        ("서울", "을", "로"),
        ("\u{1109}\u{1165}\u{110b}\u{116e}\u{11af}", "을", "로"),
        ("\u{1107}\u{116e}\u{1109}\u{1161}\u{11ab}", "을", "으로"),
        ("부산", "을", "으로"),
        ("서버", "를", "로"),
        ("0", "을", "으로"),
        ("1", "을", "로"),
        ("2", "를", "로"),
        ("3", "을", "으로"),
        ("4", "를", "로"),
        ("5", "를", "로"),
        ("6", "을", "으로"),
        ("7", "을", "로"),
        ("8", "을", "로"),
        ("9", "를", "로"),
        ("VM", "을", "으로"),
        ("nodeN", "을", "으로"),
        ("SQL", "을", "로"),
        ("R", "을", "로"),
        ("server", "을", "로"),
        ("nodeX", "를", "로"),
        ("nodeF", "를", "로"),
        ("nodeR", "을", "로"),
        ("“서울” ", "을", "로"),
        ("", "를", "로"),
        ("...", "를", "로"),
    ];
    for (value, object, direction) in rows {
        assert_eq!(Particle::Object.after(value), object, "{value}");
        assert_eq!(Particle::Direction.after(value), direction, "{value}");
    }
    for (value, subject, topic, with) in [("서버", "가", "는", "와"), ("부산", "이", "은", "과")]
    {
        assert_eq!(Particle::Subject.after(value), subject);
        assert_eq!(Particle::Topic.after(value), topic);
        assert_eq!(Particle::With.after(value), with);
    }
}

#[test]
fn pseudo_expands_text_but_keeps_values_and_selectors() {
    let pseudo = Translator::get(PSEUDO).unwrap();
    assert_eq!(pseudo.meta().language(), "Ŀaaƞɠuuaaɠee");
    assert_eq!(
        pseudo.examples().welcome("서울-12").unwrap(),
        "Ẇeeŀƈooḿee, \u{2068}서울-12\u{2069}."
    );
    assert_eq!(
        pseudo.examples().sessions(Number::count(1)).unwrap(),
        "\u{2068}1\u{2069} ŀiṽee şeeşşiooƞ"
    );
    assert_eq!(
        pseudo.examples().sessions(Number::count(2)).unwrap(),
        "\u{2068}2\u{2069} ŀiṽee şeeşşiooƞş"
    );
    assert!(LANGUAGES.iter().all(|locale| *locale != PSEUDO));
}

#[test]
fn locale_selection_uses_override_preference_system_exact_base_then_english() {
    let ko = Locale::from_tag("ko")
        .ok_or(InitError::MissingLocale)
        .unwrap();
    for tag in ["ko", "ko-KR", "ko-KP", "ko_KR.UTF-8", "KO-kr"] {
        assert_eq!(
            resolve_language(LanguagePreference::System, Some(tag), None),
            ko
        );
    }
    assert_eq!(
        resolve_language(LanguagePreference::from_tag("ko"), Some("en-US"), None),
        ko
    );
    assert_eq!(
        resolve_language(LanguagePreference::from_tag("ko"), Some("ko"), Some("en")),
        ENGLISH
    );
    assert_eq!(
        resolve_language(
            LanguagePreference::from_tag("ko"),
            Some("ko"),
            Some("unknown")
        ),
        ENGLISH
    );
    for tag in [Some("de-DE"), Some("en-US"), None] {
        assert_eq!(
            resolve_language(LanguagePreference::System, tag, None),
            ENGLISH
        );
    }
    assert_eq!(
        resolve_language(LanguagePreference::System, Some("en-XA"), None),
        ENGLISH
    );
    assert_eq!(
        resolve_language(LanguagePreference::System, None, Some("en-XA")),
        PSEUDO
    );
    assert_eq!(Locale::from_tag("en-XA"), None);
    assert_eq!(ko.native_name(), "한국어");
    assert!(ko.is_complete());
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn plain_access_has_zero_allocations_after_initialization() {
    for locale in LANGUAGES.iter().copied().chain([PSEUDO]) {
        let translator = Translator::get(locale).unwrap();
        let allocations = allocation_counter::measure(|| {
            for _ in 0..10_000 {
                let _name = std::hint::black_box(translator.meta().name());
                let _language = std::hint::black_box(translator.meta().language());
                let _system = std::hint::black_box(translator.meta().system());
                let _language_note = std::hint::black_box(translator.meta().language_note());
                for delivery in [
                    crate::prefs::TurnDelivery::Queue,
                    crate::prefs::TurnDelivery::Steer,
                    crate::prefs::TurnDelivery::Interrupt,
                ] {
                    let _name = std::hint::black_box(translator.general().delivery(delivery));
                    let _note = std::hint::black_box(translator.general().delivery_note(delivery));
                }
                let _pair_title = std::hint::black_box(translator.pairing().title());
                let _pair_warning = std::hint::black_box(translator.pairing().security_warning());
                let _confirm = std::hint::black_box(translator.pairing().confirm_description());
                let _software = std::hint::black_box(translator.about().software());
                for part in crate::about::BUNDLED {
                    let _role = std::hint::black_box(translator.about().role(part.role));
                }
                let _cached = std::hint::black_box(Translator::get(locale));
            }
        });
        assert_eq!(allocations.count_total, 0);
        assert_eq!(allocations.bytes_total, 0);
    }
}

#[test]
fn unknown_or_checking_only_stored_tags_become_system() {
    assert_eq!(
        LanguagePreference::from_tag("unknown"),
        LanguagePreference::System
    );
    assert_eq!(
        LanguagePreference::from_tag("en-XA"),
        LanguagePreference::System
    );
    assert_eq!(LanguagePreference::from_tag("system").tag(), "system");
    assert_eq!(LanguagePreference::from_tag("ko").tag(), "ko");
}

#[test]
fn stored_preferences_are_tags_and_unknown_values_fall_back_to_system() {
    for (json, canonical) in [
        ("\"system\"", "system"),
        ("\"ko\"", "ko"),
        ("\"en\"", "en"),
        ("\"removed-language\"", "system"),
        ("\"en-XA\"", "system"),
    ] {
        let preference: LanguagePreference = serde_json::from_str(json).unwrap();
        assert_eq!(preference.tag(), canonical);
        assert_eq!(
            serde_json::to_string(&preference).unwrap(),
            format!("\"{canonical}\"")
        );
    }
}

#[test]
fn host_idle_cleanup_keeps_tooltip_paragraphs_and_formats_the_reported_delay() {
    let en = Translator::get(ENGLISH).unwrap();
    let fr = Translator::get(Locale::from_tag("fr").unwrap()).unwrap();
    let ru = Translator::get(Locale::from_tag("ru").unwrap()).unwrap();

    assert_eq!(
        en.host_agents().idle_info(),
        "Stops the agent's process while keeping its conversation. Send a message to resume.\n\nActive work, pending notifications, and provider safety checks prevent cleanup."
    );
    assert_eq!(fr.about().machine_offline(), "Hors ligne");
    assert_eq!(
        fr.host_agents().idle_default_hint(),
        "Libère de la mémoire après une heure d’inactivité."
    );
    assert_eq!(
        fr.host_agents().idle_minutes(Number::count(1)).unwrap(),
        "Libère de la mémoire après une minute d’inactivité."
    );
    assert_eq!(
        ru.host_agents().idle_minutes(Number::count(22)).unwrap(),
        "Освобождает память через \u{2068}22\u{2069} минуты бездействия."
    );
}

#[test]
fn archive_and_board_keep_machine_names_and_use_the_selected_catalog() {
    let ja = Translator::get(Locale::from_tag("ja").unwrap()).unwrap();
    let ar = Translator::get(Locale::from_tag("ar").unwrap()).unwrap();
    assert_eq!(
        ja.board().archive_search(),
        "アーカイブ済みセッションを検索"
    );
    assert_eq!(ja.board().archive_no_results(), "結果が見つかりません。");
    assert_eq!(
        ja.board().empty_machine("test-01").unwrap(),
        "\u{2068}test-01\u{2069} にセッションはまだありません"
    );
    assert_eq!(
        ar.board().archive_more(Number::count(30)).unwrap(),
        "عرض \u{2068}٣٠\u{2069} أخرى"
    );
}

#[test]
fn arabic_permission_labels_localize_once_actions_without_changing_provider_grants() {
    use crate::timeline::{AnswerWords, answer_words};
    use vessel_proto::{PermissionOption, PermissionOptionId, PermissionOptionKind};

    let words = Translator::get(Locale::from_tag("ar").unwrap())
        .unwrap()
        .chat_permission();
    let grant = "Allow on this session: fixture/path.rs";
    let options = [
        PermissionOption {
            id: PermissionOptionId::new("once"),
            name: "Yes".to_owned(),
            kind: PermissionOptionKind::AllowOnce,
        },
        PermissionOption {
            id: PermissionOptionId::new("scope"),
            name: grant.to_owned(),
            kind: PermissionOptionKind::AllowAlways,
        },
        PermissionOption {
            id: PermissionOptionId::new("deny"),
            name: "No".to_owned(),
            kind: PermissionOptionKind::RejectOnce,
        },
    ];
    let labels = answer_words(&options, |kind| words.option_label(kind));
    assert!(matches!(labels[1], AnswerWords::Agent(value) if value == grant));
    assert_eq!(
        labels
            .into_iter()
            .map(|answer| words.answer_label(answer))
            .collect::<Vec<_>>(),
        ["سماح", grant, "رفض"]
    );
    assert_eq!(
        words.count(Number::count(1), Number::count(3)).unwrap(),
        "\u{2068}١\u{2069} من \u{2068}٣\u{2069}"
    );
}

#[test]
fn sidebar_statuses_match_the_active_catalog_and_have_distinct_buckets() {
    use crate::attention::Bucket;

    let ar = Translator::get(Locale::from_tag("ar").unwrap()).unwrap();
    let ko = Translator::get(Locale::from_tag("ko").unwrap()).unwrap();
    assert_eq!(
        [
            Bucket::NeedsInput,
            Bucket::Failed,
            Bucket::Working,
            Bucket::Review,
            Bucket::Done,
        ]
        .map(|bucket| ar.sidebar().bucket(bucket)),
        [
            "بانتظار إدخال",
            "فشل",
            "قيد العمل",
            "جاهز للمراجعة",
            "مكتمل"
        ]
    );
    assert_eq!(ko.sidebar().bucket(Bucket::Review), "검토 대기");
}
