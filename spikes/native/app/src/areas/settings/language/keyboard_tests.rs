//! Complete GPUI key gestures against the rendered General settings page.

use gpui::{
    AppContext as _, Entity, FocusHandle, KeyDownEvent, KeyUpEvent, Keystroke, Render,
    Subscription, TestAppContext, VisualTestContext, WindowOptions, size,
};
use tokio::sync::mpsc;
use vessel_app_kit::ui::{
    Context, InteractiveElement as _, ParentElement as _, Styled as _, Window, div, px,
};
use vessel_app_kit::{Scheme, Tokens};
use vessel_app_link::{Command, Link};
use vessel_app_view::{localization::LanguagePreference, settings::Section};

use crate::areas::settings;
use crate::routes::Route;
use crate::shell::{Shell, language_tests};

struct Probe {
    shell: Entity<Shell>,
    start: FocusHandle,
    _redraw: Subscription,
}

impl Render for Probe {
    fn render(
        &mut self,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) -> impl gpui::IntoElement {
        let start = self.start.clone();
        self.shell.update(cx, |shell, cx| {
            super::retire_hidden(shell, window);
            div()
                .size_full()
                .flex()
                .flex_col()
                .child(
                    div()
                        .id("language-keyboard-start")
                        .track_focus(&start)
                        .child("Keyboard start"),
                )
                .child(settings::render(
                    shell,
                    &Tokens::of(Scheme::Dark),
                    window,
                    cx,
                ))
        })
    }
}

#[gpui::test]
fn language_keyboard_choice_saves_once_and_leaving_general_retires_the_menu(
    cx: &mut TestAppContext,
) {
    let (shell, mut commands, cx) = setup(cx);
    press(cx, "tab");
    let opener = shell.read_with(cx, |shell, _| shell.areas.settings.language.trigger.clone());
    assert!(cx.update(|window, _| opener.is_focused(window)));
    press(cx, "space");
    assert!(is_open(&shell, cx));
    assert!(!cx.update(|window, _| opener.is_focused(window)));
    press(cx, "escape");
    assert!(!is_open(&shell, cx));
    assert!(cx.update(|window, _| opener.is_focused(window)));
    assert!(saved(&mut commands).is_empty());

    press(cx, "enter");
    assert!(is_open(&shell, cx));
    assert!(!cx.update(|window, _| opener.is_focused(window)));
    let spanish = LanguagePreference::from_tag("es");
    let index = LanguagePreference::choices()
        .position(|choice| choice == spanish)
        .unwrap();
    for _ in 0..=index {
        press(cx, "down");
    }
    press(cx, "enter");
    assert!(!is_open(&shell, cx));
    assert!(cx.update(|window, _| opener.is_focused(window)));
    assert_eq!(saved(&mut commands), [spanish]);
    shell.read_with(cx, |shell, _| {
        assert_eq!(shell.words.locale().tag(), "es");
        assert_eq!(shell.words.meta().language(), "Idioma");
        assert_eq!(shell.words.settings_frame().title(), "Ajustes");
        assert_eq!(shell.words.general().setup_title(), "Configuración inicial");
    });

    press(cx, "space");
    assert!(is_open(&shell, cx));
    press(cx, "down");
    press(cx, "enter");
    assert!(!is_open(&shell, cx));
    assert!(cx.update(|window, _| opener.is_focused(window)));
    assert_eq!(saved(&mut commands), [LanguagePreference::System]);

    press(cx, "space");
    assert!(is_open(&shell, cx));
    press(cx, "down");
    press(cx, "down");
    shell.update(cx, |shell, cx| {
        shell.settings_section(Section::Appearance, cx);
    });
    assert!(!is_open(&shell, cx));
    // Dispatch before deliberately repainting the new section. An old
    // menu listener cannot commit the highlighted language.
    gesture(cx, "enter");
    assert!(saved(&mut commands).is_empty());
    assert_eq!(
        shell.read_with(cx, |shell, _| shell.prefs.settings.language),
        LanguagePreference::System
    );
}

#[gpui::test]
fn a_layout_change_that_hides_general_retires_its_language_menu(cx: &mut TestAppContext) {
    let (shell, mut commands, cx) = setup(cx);
    press(cx, "tab");
    press(cx, "space");
    assert!(is_open(&shell, cx));
    press(cx, "down");
    press(cx, "down");

    cx.simulate_resize(size(px(400.0), px(650.0)));
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(!is_open(&shell, cx));
    press(cx, "enter");
    assert!(saved(&mut commands).is_empty());
    assert_eq!(
        shell.read_with(cx, |shell, _| shell.prefs.settings.language),
        LanguagePreference::System
    );
}

fn setup(
    cx: &mut TestAppContext,
) -> (
    Entity<Shell>,
    mpsc::Receiver<Command>,
    &mut VisualTestContext,
) {
    language_tests::init(cx);
    let (link, commands) = Link::detached(16).unwrap();
    let start = cx.update(|cx| cx.focus_handle().tab_stop(true));
    let probe_start = start.clone();
    let (window, shell) = cx.update(|cx| {
        let mut mounted = None;
        let window = cx
            .open_window(WindowOptions::default(), |window, cx| {
                let shell = cx.new(|cx| {
                    let mut shell = Shell::with_test_link(window, cx, link);
                    shell.route = Route::Settings;
                    shell.areas.settings.section = Section::General;
                    shell
                });
                mounted = Some(shell.clone());
                let probe = cx.new(|cx| Probe {
                    _redraw: cx.observe(&shell, |_, _, cx| cx.notify()),
                    shell,
                    start: probe_start,
                });
                vessel_app_kit::root(probe, window, cx)
            })
            .unwrap();
        (window, mounted.unwrap())
    });
    let cx = VisualTestContext::from_window(window.into(), cx).into_mut();
    cx.simulate_resize(size(px(1280.0), px(800.0)));
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.activate_window();
        start.focus(window, cx);
    });
    cx.run_until_parked();
    (shell, commands, cx)
}

fn is_open(shell: &Entity<Shell>, cx: &VisualTestContext) -> bool {
    shell.read_with(cx, |shell, _| shell.areas.settings.language.list.is_open())
}

fn press(cx: &mut VisualTestContext, key: &'static str) {
    // The trigger's click needs key-down and key-up in one focus generation.
    cx.update(|window, cx| window.draw(cx).clear(cx));
    gesture(cx, key);
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

fn gesture(cx: &mut VisualTestContext, key: &'static str) {
    let keystroke = Keystroke::parse(key).unwrap();
    cx.simulate_event(KeyDownEvent {
        keystroke: keystroke.clone(),
        is_held: false,
        prefer_character_input: false,
    });
    cx.simulate_event(KeyUpEvent { keystroke });
}

fn saved(commands: &mut mpsc::Receiver<Command>) -> Vec<LanguagePreference> {
    std::iter::from_fn(|| commands.try_recv().ok())
        .filter_map(|command| {
            if let Command::SavePrefs(prefs) = command {
                Some(prefs.settings.language)
            } else {
                None
            }
        })
        .collect()
}

#[gpui::test]
fn arabic_language_menu_mirrors_its_reading_edges_and_preserves_key_and_focus_order(
    cx: &mut TestAppContext,
) {
    let (shell, mut commands, cx) = setup(cx);
    let control_side = |cx: &mut VisualTestContext| {
        let row = cx.debug_bounds("settings-language-reading-row").unwrap();
        let trigger = cx.debug_bounds("settings-language-trigger").unwrap();
        trigger.center().x < row.center().x
    };
    let first_option_side = |cx: &mut VisualTestContext| {
        let row = cx.debug_bounds("combobox-row-0").unwrap();
        let label = cx.debug_bounds("combobox-option-label-0").unwrap();
        label.center().x > row.center().x
    };
    assert!(!control_side(cx));
    press(cx, "tab");
    let trigger = shell.read_with(cx, |shell, _| shell.areas.settings.language.trigger.clone());
    assert!(cx.update(|window, _| trigger.is_focused(window)));
    press(cx, "space");
    assert!(is_open(&shell, cx));
    assert!(!first_option_side(cx));

    let arabic = LanguagePreference::from_tag("ar");
    choose(cx, arabic);
    assert_eq!(saved(&mut commands), [arabic]);
    assert!(!is_open(&shell, cx));
    assert!(cx.update(|window, _| trigger.is_focused(window)));
    assert!(control_side(cx));

    press(cx, "enter");
    assert!(is_open(&shell, cx));
    assert!(first_option_side(cx));
    press(cx, "escape");
    assert!(cx.update(|window, _| trigger.is_focused(window)));
    assert!(saved(&mut commands).is_empty());

    press(cx, "space");
    let english = LanguagePreference::from_tag("en");
    choose(cx, english);
    assert_eq!(saved(&mut commands), [english]);
    assert!(cx.update(|window, _| trigger.is_focused(window)));
    assert!(!control_side(cx));
}

fn choose(cx: &mut VisualTestContext, language: LanguagePreference) {
    let index = LanguagePreference::choices()
        .position(|choice| choice == language)
        .unwrap();
    for _ in 0..=index {
        press(cx, "down");
    }
    press(cx, "enter");
}
