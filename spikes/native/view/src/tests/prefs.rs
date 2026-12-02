//! The page's `data/prefs.test.ts`, `compose-keys.test.ts` and the
//! bridge's own tests of the same document (`wire/prefs.rs`,
//! `wire/prefs/keys.rs`, `wire/prefs/change.rs`): the same JSON, the
//! same rules, plus the app-only language preference.
//!
//! `sidebar.trailing` is the field the page packet writes (`diff`,
//! `timestamp`, or `none`). Absent, it reads as last activity. This
//! fixture includes it so the two packets stack.

use std::collections::BTreeMap;

use vessel_proto::{ChoiceValue, HarnessKind, NodeId, OptionId, OptionValueId};

use crate::files::{FileFault, FileProblem};
use crate::prefs::{
    ActionId, AgentKind, Bindings, Choices, ContentWidth, ConversationDisplay, ExplorerSort,
    Grouping, InvalidActionId, InvalidKeyBinding, Kept, KeyBinding, LaunchOnly, MAX_ACTIONS,
    MAX_MACHINES, MachineDefaults, Panel, PreferenceChange, Preferences, Refused, SendKey,
    ShortcutEdit, ShortcutTarget, SidebarTrailing, SidebarView, TerminalPreferences, Theme,
    TurnDelivery,
};

const DEFAULT: &str = r#"{"appearance":{"theme":"system","interface_size":14,"code_size":12,"content_width":"comfortable","conversation":"full"},"layout":{"sidebar":"shown","inspector":"shown","explorer_sort":"name"},"composer":{"send":"enter","delivery":"steer"},"shortcuts":{},"notifications":{"alerts":"off","title":true},"sidebar":{"group":"machine","sort":"created","ended":true,"labels":[],"usage":false,"trailing":"timestamp"},"usage":{"display":"used","host":null,"pins":null},"defaults":{}}"#;

/// The usage section both documents share (ADR 0107).
const USAGE: &str = r#""usage":{"display":"used","host":null,"pins":null}"#;

fn change(json: &str) -> PreferenceChange {
    serde_json::from_str(json).unwrap()
}

fn apply(prefs: &Preferences, json: &str) -> Preferences {
    prefs.changed(&change(json)).unwrap()
}

#[test]
fn defaults_are_the_contracts() {
    let values = Preferences::default();
    // Keep the page/bridge fixture unchanged and derive the native document
    // from it. Both carry the usage section (display, host, pins; ADR 0107):
    // the native one writes it first, so a stored document keeps its order,
    // and keeps whether the sidebar shows the summary in its sidebar
    // navigation instead of the bridge's `sidebar.usage`. The native document
    // adds two explicit fields (the language, and Appearance's Animations,
    // word 39) and has no `sidebar.labels`: the page's workspace label filter
    // is not on the native sidebar, and a page document's filter is ignored
    // when read. Both steer a turn sent while one runs (Paseo's default; the
    // owner's word 45 here, ADR 0108 on the page). It groups the sidebar by
    // project, Paseo's default (TRACKER 682), where the page and the bridge
    // still default to machine (the page draws project as machine until
    // TRACKER 812). Every other byte of its defaults comes from that
    // fixture.
    let native_default = DEFAULT
        .replacen(&format!(",{USAGE}"), "", 1)
        .replacen(r#","usage":false"#, "", 1)
        .replacen(r#","labels":[]"#, "", 1)
        .replacen('{', &format!(r#"{{{USAGE},"language":"system","#), 1)
        .replacen(
            r#""conversation":"full""#,
            r#""conversation":"collapse_turns","chat_outline":"shown","animations":"on""#,
            1,
        )
        .replacen(r#""group":"machine""#, r#""group":"project""#, 1);
    assert_eq!(serde_json::to_string(&values).unwrap(), native_default);
    assert_eq!(
        serde_json::from_str::<Preferences>(&native_default).unwrap(),
        values
    );
    // An existing explicit page display and group remain the user's choice.
    let mut page = serde_json::from_str::<Preferences>(DEFAULT).unwrap();
    assert_eq!(page.sidebar.group, Grouping::Machine);
    assert_eq!(page.appearance.conversation, ConversationDisplay::Full);
    page.appearance.conversation = ConversationDisplay::CollapseTurns;
    let page = Preferences {
        sidebar: SidebarView {
            group: Grouping::Project,
            ..page.sidebar
        },
        ..page
    };
    assert_eq!(page, values);
    assert_eq!(serde_json::from_str::<Preferences>("{}").unwrap(), values);
}

#[test]
fn old_or_unrecognized_chat_display_keeps_full_and_new_profiles_collapse_turns() {
    assert_eq!(
        Preferences::default().appearance.conversation,
        ConversationDisplay::CollapseTurns
    );
    for old in [
        r#"{"appearance":{}}"#,
        r#"{"appearance":{"conversation":"future"}}"#,
        r#"{"appearance":{"conversation":null}}"#,
    ] {
        let read: Preferences = serde_json::from_str(old).unwrap();
        assert_eq!(read.appearance.conversation, ConversationDisplay::Full);
        assert_eq!(read.appearance.chat_outline, Panel::Shown);
        assert!(!read.appearance.auto_expand_reasoning);
    }
}

#[test]
fn a_sidebar_without_trailing_is_last_activity() {
    let prefs = serde_json::from_str::<Preferences>(
        r#"{"sidebar":{"group":"machine","sort":"created","ended":true}}"#,
    )
    .unwrap();
    assert_eq!(prefs.sidebar.trailing, SidebarTrailing::Timestamp);
    assert_eq!(
        serde_json::from_str::<PreferenceChange>(r#"{"set":"sidebar_trailing","value":"diff"}"#)
            .unwrap(),
        PreferenceChange::SidebarTrailing(SidebarTrailing::Diff)
    );
}

/// The native default grouping is Project (TRACKER 682); a document that
/// names another keeps it, one that names none takes Project, and
/// `project` reads and writes as the bridge spells it.
#[test]
fn project_is_the_default_grouping_and_a_stored_choice_is_kept() {
    let missing: Preferences = serde_json::from_str(r#"{"sidebar":{"sort":"created"}}"#).unwrap();
    assert_eq!(missing.sidebar.group, Grouping::Project);
    let machine: Preferences = serde_json::from_str(r#"{"sidebar":{"group":"machine"}}"#).unwrap();
    assert_eq!(machine.sidebar.group, Grouping::Machine);
    let project: Preferences = serde_json::from_str(r#"{"sidebar":{"group":"project"}}"#).unwrap();
    assert_eq!(project.sidebar.group, Grouping::Project);
    assert!(
        serde_json::to_string(&project)
            .unwrap()
            .contains(r#""group":"project""#)
    );
}

/// Folded projects are written only while one is folded, and read back.
#[test]
fn folded_projects_are_kept_only_when_there_are_some() {
    let mut values = Preferences::default();
    assert!(
        !serde_json::to_string(&values)
            .unwrap()
            .contains("folded_projects")
    );
    let project = vessel_proto::ProjectId::random();
    values.folded_projects.toggle("laptop", project);
    assert!(values.folded_projects.contains("laptop", project));
    let text = serde_json::to_string(&values).unwrap();
    assert!(text.contains("folded_projects"), "{text}");
    let read: Preferences = serde_json::from_str(&text).unwrap();
    assert!(read.folded_projects.contains("laptop", project));
    assert!(!read.folded_projects.contains("build-server", project));
    values.folded_projects.toggle("laptop", project);
    assert!(values.folded_projects.is_empty());
}

/// Ended sessions: a document without the field lists them (Paseo's, and
/// 0.0.0.0.16's); one the person turned off stays off; an unreadable value
/// lists them as a missing one does.
#[test]
fn ended_sessions_are_listed_unless_turned_off() {
    let missing: Preferences =
        serde_json::from_str(r#"{"sidebar":{"group":"status","sort":"activity"}}"#).unwrap();
    assert!(missing.sidebar.ended);
    assert_eq!(missing.sidebar.group, Grouping::Status);
    let off: Preferences = serde_json::from_str(r#"{"sidebar":{"ended":false}}"#).unwrap();
    assert!(!off.sidebar.ended);
    let unreadable: Preferences = serde_json::from_str(r#"{"sidebar":{"ended":"yes"}}"#).unwrap();
    assert!(unreadable.sidebar.ended);
    assert!(Preferences::default().sidebar.ended);
}

/// "the first paint": the values written, and the defaults for the rest.
#[test]
fn the_values_written_and_the_defaults_for_the_rest() {
    let values: Preferences = serde_json::from_str(
        r#"{"appearance":{"theme":"dark","interface_size":16,"code_size":13,"content_width":"wide"}}"#,
    )
    .unwrap();
    let appearance = values.appearance;
    assert_eq!(appearance.theme, Theme::Dark);
    assert_eq!(appearance.interface_size.get(), 16);
    assert_eq!(appearance.code_size.get(), 13);
    assert_eq!(appearance.content_width, ContentWidth::Wide);
    assert_eq!(values.composer, Preferences::default().composer);
}

/// "a value out of range or missing is the default": one setting, not the
/// document.
#[test]
fn a_value_out_of_range_or_unknown_is_the_default() {
    let values: Preferences = serde_json::from_str(
        r#"{"appearance":{"interface_size":40,"theme":"sepia","code_size":11},"layout":"wide","notifications":{"title":"yes"}}"#,
    )
    .unwrap();
    assert_eq!(values.appearance.interface_size.get(), 14);
    assert_eq!(values.appearance.theme, Theme::System);
    assert_eq!(values.appearance.code_size.get(), 11);
    assert_eq!(values.layout, Preferences::default().layout);
    assert!(values.notifications.title);
    // A map is read entry by entry (the bridge's `Entries`).
    let values: Preferences = serde_json::from_str(
        r#"{"shortcuts":{"find":["Mod+K"],"palette":["mod+k"],"Bad":["/"]},"defaults":{"not-a-node":{}}}"#,
    )
    .unwrap();
    assert_eq!(
        serde_json::to_string(&values.shortcuts).unwrap(),
        r#"{"find":["Mod+K"]}"#
    );
    assert!(values.defaults.is_empty());
}

#[test]
fn one_setting_the_others_kept() {
    let next = apply(
        &Preferences::default(),
        r#"{"set":"send","value":"mod_enter"}"#,
    );
    assert_eq!(next.composer.send, SendKey::ModEnter);
    assert_eq!(next.appearance, Preferences::default().appearance);
}

#[test]
fn the_send_key_and_the_delivery_are_the_composers_two_settings() {
    let steer = apply(
        &Preferences::default(),
        r#"{"set":"delivery","value":"steer"}"#,
    );
    let both = apply(&steer, r#"{"set":"send","value":"mod_enter"}"#);
    assert_eq!(both.composer.send, SendKey::ModEnter);
    assert_eq!(both.composer.delivery, TurnDelivery::Steer);
}

#[test]
fn shortcut_edits_together_default_removes_the_override() {
    let set = apply(
        &Preferences::default(),
        r#"{"set":"shortcuts","value":{"edits":[
            {"action":"find","to":{"kind":"bindings","keys":["Mod+K"]}},
            {"action":"palette","to":{"kind":"bindings","keys":["/"]}}]}}"#,
    );
    assert_eq!(
        serde_json::to_string(&set.shortcuts).unwrap(),
        r#"{"find":["Mod+K"],"palette":["/"]}"#
    );
    let back = apply(
        &set,
        r#"{"set":"shortcuts","value":{"edits":[{"action":"find","to":{"kind":"default"}}]}}"#,
    );
    assert_eq!(
        serde_json::to_string(&back.shortcuts).unwrap(),
        r#"{"palette":["/"]}"#
    );
    assert!(
        apply(&back, r#"{"set":"reset_shortcuts"}"#)
            .shortcuts
            .is_empty()
    );
}

#[test]
fn a_machines_defaults_and_forgetting_them() {
    let node = NodeId::random();
    let agent = apply(
        &Preferences::default(),
        &format!(r#"{{"set":"default_agent","value":{{"node":"{node}","agent":"codex"}}}}"#),
    );
    let choices = apply(
        &agent,
        &format!(
            r#"{{"set":"agent_defaults","value":{{"node":"{node}","agent":"codex","profile":null,
                "choices":{{"model":{{"kind":"select","value":"gpt"}}}}}}}}"#
        ),
    );
    let machine = &choices.defaults[&node];
    assert_eq!(machine.agent, Some(HarnessKind::Codex));
    assert_eq!(
        serde_json::to_string(machine).unwrap(),
        r#"{"agent":"codex","agents":{"codex":{"profile":null,"choices":{"model":{"kind":"select","value":"gpt"}}}}}"#
    );
    let forgot = apply(
        &choices,
        &format!(r#"{{"set":"forget_defaults","value":{{"node":"{node}"}}}}"#),
    );
    assert!(forgot.defaults.is_empty());
}

/// The bridge's `changed`: a change that grows past a bound is refused;
/// one that does not grow always applies.
#[test]
fn a_change_past_a_bound_is_refused() {
    let mut full = Preferences::default();
    for n in 0..MAX_ACTIONS {
        let _old = full.shortcuts.insert(
            format!("a{n}").parse::<ActionId>().unwrap(),
            Bindings::default(),
        );
    }
    let one_more = PreferenceChange::Shortcuts {
        edits: vec![ShortcutEdit {
            action: "more".parse().unwrap(),
            to: ShortcutTarget::Default,
        }]
        .try_into()
        .unwrap(),
    };
    // A default edit of an action not kept does not grow it.
    assert!(full.changed(&one_more).is_ok());
    let grow = PreferenceChange::Shortcuts {
        edits: vec![ShortcutEdit {
            action: "more".parse().unwrap(),
            to: ShortcutTarget::Bindings {
                keys: Bindings::default(),
            },
        }]
        .try_into()
        .unwrap(),
    };
    assert_eq!(full.changed(&grow), Err(Refused::Actions));
    for _ in 0..MAX_MACHINES {
        let _old = full
            .defaults
            .insert(NodeId::random(), MachineDefaults::default());
    }
    let another = PreferenceChange::DefaultAgent {
        node: NodeId::random(),
        agent: None,
    };
    assert_eq!(full.changed(&another), Err(Refused::Machines));
    let mine = *full.defaults.keys().next().unwrap();
    let again = PreferenceChange::DefaultAgent {
        node: mine,
        agent: Some(HarnessKind::Gemini),
    };
    assert!(full.changed(&again).is_ok());
}

/// The bridge's `changes_are_tagged_by_setting_with_their_value`.
#[test]
fn changes_are_tagged_by_setting_with_their_value() {
    assert_eq!(
        change(r#"{"set":"theme","value":"dark"}"#),
        PreferenceChange::Theme(Theme::Dark)
    );
    assert_eq!(
        change(r#"{"set":"inspector_panel","value":"hidden"}"#),
        PreferenceChange::InspectorPanel(Panel::Hidden)
    );
    assert_eq!(
        change(r#"{"set":"explorer_sort","value":"modified"}"#),
        PreferenceChange::ExplorerSort(ExplorerSort::Modified)
    );
    for refused in [
        r#"{"set":"interface_size","value":21}"#,
        r#"{"set":"code_size","value":9}"#,
        r#"{"set":"theme","value":"sepia"}"#,
        r#"{"set":"delivery","value":"start"}"#,
        r#"{"set":"shortcuts","value":{"edits":[{"action":"palette","to":{"kind":"bindings","keys":["Mod+K","/","N"]}}]}}"#,
        r#"{"set":"shortcuts","value":{"edits":[{"action":"palette","to":{"kind":"bindings","keys":["mod+k"]}}]}}"#,
        r#"{"set":"what","value":1}"#,
    ] {
        assert!(
            serde_json::from_str::<PreferenceChange>(refused).is_err(),
            "{refused}"
        );
    }
    let too_many: Vec<String> = (0..=crate::prefs::MAX_EDITS)
        .map(|n| format!(r#"{{"action":"a{n}","to":{{"kind":"default"}}}}"#))
        .collect();
    let text = format!(
        r#"{{"set":"shortcuts","value":{{"edits":[{}]}}}}"#,
        too_many.join(",")
    );
    assert!(serde_json::from_str::<PreferenceChange>(&text).is_err());
}

#[test]
fn an_agents_choices_are_bounded() {
    let choice = |n: usize| {
        (
            OptionId::new(format!("o{n}")),
            ChoiceValue::Select {
                value: OptionValueId::new("v"),
            },
        )
    };
    let eight: BTreeMap<_, _> = (0..8).map(choice).collect();
    assert!(Choices::try_from(eight).is_ok());
    let nine: BTreeMap<_, _> = (0..9).map(choice).collect();
    assert!(Choices::try_from(nine).is_err());
    let long: BTreeMap<_, _> = [(
        OptionId::new("x".repeat(65)),
        ChoiceValue::Toggle { on: true },
    )]
    .into_iter()
    .collect();
    assert!(Choices::try_from(long).is_err());
    assert!(AgentKind(HarnessKind::ClaudeCode) < AgentKind(HarnessKind::Codex));
}

#[test]
fn launch_only_reason_keeps_its_typed_json_representation() {
    assert_eq!(
        serde_json::to_string(&Kept::ThisLaunch {
            why: LaunchOnly::Unreadable {
                fault: FileFault {
                    path: "/c".to_owned(),
                    at: None,
                    problem: FileProblem::WrongKind,
                    field: None,
                },
            }
        })
        .unwrap(),
        r#"{"kind":"this_launch","why":{"kind":"unreadable","fault":{"path":"/c","at":null,"problem":"wrong_kind","field":null}}}"#
    );
}

/// The bridge's `bindings_have_one_spelling`.
#[test]
fn bindings_have_one_spelling() {
    for good in [
        "Mod+K",
        "Alt+[",
        "G S",
        "/",
        "Shift+/",
        "Mod+Shift+B",
        "Ctrl+Alt+Shift+Meta+F12",
        "Mod+,",
        "Alt+1",
        "N",
        "Mod+-",
        "Mod+=",
        "Mod+\\",
        "Mod+'",
        "`",
        "Mod+Enter",
        "Shift+PageDown",
        "G M",
        "Mod+K Mod+S",
    ] {
        let binding: KeyBinding = good.parse().unwrap();
        assert_eq!(binding.as_str(), good);
    }
    for (input, canonical) in [
        ("Cmd+K", "Meta+K"),
        ("Shift+Mod+K", "Mod+Shift+K"),
        ("A B C", "A B C"),
        ("Mod+Shift+?", "Mod+Shift+?"),
        ("?", "?"),
        ("Ctrl+Digit", "Ctrl+Digit"),
        ("Ctrl+Insert", "Ctrl+Insert"),
    ] {
        assert_eq!(input.parse::<KeyBinding>().unwrap().as_str(), canonical);
    }
    for bad in [
        "k",
        "Mod+",
        "Mod+Mod+K",
        "Plus",
        "Mod+K ",
        "",
        " ",
        "G  S",
        "mod+K",
        "Mod+F13",
        "Mod++",
    ] {
        assert!(bad.parse::<KeyBinding>().is_err(), "{bad:?}");
    }
    let too_long = "K ".repeat(crate::shortcuts::sequence::MAX_SEQUENCE_BYTES);
    assert_eq!(
        too_long.parse::<KeyBinding>(),
        Err(InvalidKeyBinding::Sequence(
            crate::shortcuts::sequence::SequenceError::TooLong
        ))
    );

    let binding: KeyBinding = serde_json::from_str("\"Alt+]\"").unwrap();
    assert_eq!(serde_json::to_string(&binding).unwrap(), "\"Alt+]\"");
    assert!(serde_json::from_str::<KeyBinding>("\"Alt+}\"").is_err());
}

/// The bridge's `action_ids_are_the_pages_own_shape`.
#[test]
fn action_ids_are_the_pages_own_shape() {
    for good in ["palette", "go-sessions", "session-9", &"a".repeat(96)] {
        assert_eq!(good.parse::<ActionId>().unwrap().as_str(), good);
    }
    for bad in [
        "",
        "9-lives",
        "-x",
        "Palette",
        "go_sessions",
        "a b",
        &"a".repeat(97),
    ] {
        assert_eq!(bad.parse::<ActionId>(), Err(InvalidActionId), "{bad:?}");
    }
}

/// Word 39: Animations is kept, changed alone, and an unknown value reads
/// as the default (on) rather than failing the whole document.
#[test]
fn animations_are_kept_changed_alone_and_lenient() {
    use crate::prefs::Animations;
    let values = Preferences::default();
    assert_eq!(values.appearance.animations, Animations::On);
    let off = values
        .changed(&PreferenceChange::Animations(Animations::Off))
        .unwrap();
    assert_eq!(off.appearance.animations, Animations::Off);
    assert!(!off.appearance.animations.on());
    assert_eq!(off.appearance.theme, values.appearance.theme);
    let read: Preferences = serde_json::from_str(r#"{"appearance":{"animations":"off"}}"#).unwrap();
    assert_eq!(read.appearance.animations, Animations::Off);
    let unknown: Preferences =
        serde_json::from_str(r#"{"appearance":{"animations":"sometimes"}}"#).unwrap();
    assert_eq!(unknown.appearance.animations, Animations::On);
}

#[test]
fn reasoning_expansion_defaults_off_and_round_trips_a_user_choice() {
    let original: Preferences = serde_json::from_str(DEFAULT).unwrap();
    assert!(!original.appearance.auto_expand_reasoning);
    let enabled = original
        .changed(&PreferenceChange::AutoExpandReasoning(true))
        .unwrap();
    let reopened: Preferences =
        serde_json::from_str(&serde_json::to_string(&enabled).unwrap()).unwrap();
    assert!(reopened.appearance.auto_expand_reasoning);
    assert_eq!(
        reopened
            .changed(&PreferenceChange::AutoExpandReasoning(false))
            .unwrap(),
        original
    );
}

#[test]
fn folds_follow_the_lists_and_the_book() {
    use crate::prefs::{FoldedProjects, ProjectKeyed};
    use vessel_proto::ProjectId;
    let (shop, docs) = (ProjectId::random(), ProjectId::random());
    let mut folds = FoldedProjects::default();
    folds.toggle("laptop", shop);
    folds.toggle("laptop", docs);
    folds.toggle("gpu-box", shop);
    // A whole list without shop drops laptop's fold of it, nothing else.
    assert!(folds.keep_listed("laptop", &[docs]));
    assert!(!folds.contains("laptop", shop));
    assert!(folds.contains("laptop", docs));
    assert!(folds.contains("gpu-box", shop));
    assert!(!folds.keep_listed("laptop", &[docs]));
    // A rename keeps the folds under the new name.
    assert!(folds.rename_machine("laptop", "workstation"));
    assert!(folds.contains("workstation", docs));
    assert!(!folds.contains("laptop", docs));
    assert!(!folds.rename_machine("laptop", "elsewhere"));
    // A forgotten machine's folds go.
    assert!(folds.forget_machine("gpu-box"));
    assert!(!folds.contains("gpu-box", shop));
    assert!(!folds.forget_machine("gpu-box"));
}

/// Settings > Terminal's scrollback (P3): written only once changed, read
/// as Paseo's schema reads it (clamped into 0 through 1,000,000, a fraction
/// floored, anything else the default).
#[test]
fn the_terminal_scrollback_is_written_once_changed_and_read_clamped() {
    use crate::terminal::ScrollbackLines;
    let changed = Preferences {
        terminal: TerminalPreferences {
            scrollback: ScrollbackLines::clamped(500),
        },
        ..Preferences::default()
    };
    let written = serde_json::to_string(&changed).unwrap();
    assert!(
        written.ends_with(r#","terminal":{"scrollback":500}}"#),
        "{written}"
    );
    assert_eq!(
        serde_json::from_str::<Preferences>(&written).unwrap(),
        changed
    );
    let read = |stored: &str| {
        let text = format!(r#"{{"terminal":{{"scrollback":{stored}}}}}"#);
        serde_json::from_str::<Preferences>(&text)
            .unwrap()
            .terminal
            .scrollback
            .get()
    };
    assert_eq!(read("2000000"), 1_000_000);
    assert_eq!(read("12.9"), 12);
    assert_eq!(read("-5"), 0);
    assert_eq!(read(r#""many""#), 10_000);
}
