//! Real input controls against an isolated shell, with no link or updater.
//!
//! A replacement typed after changing language checks the retained caret and
//! selection through behavior, without exposing toolkit input internals.

use gpui::{AppContext as _, Render, TestAppContext};
use vessel_app_kit::ui::{Context, Entity, IntoElement, Window};
use vessel_app_kit::{Scheme, SchemeChoice, TextField, Tokens};
use vessel_app_link::Prefs;
use vessel_app_view::localization::{ENGLISH, Locale, Translator};

use super::*;

pub(crate) type Setup = fn(&mut Shell, &mut Window, &mut Context<'_, Shell>);
type Field = fn(&Shell) -> &TextField;

struct Probe {
    shell: Entity<Shell>,
    field: Field,
}

impl Render for Probe {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let target = self.field;
        self.shell.update(cx, |shell, cx| {
            target(shell).element(&Tokens::of(Scheme::Dark), false, cx)
        })
    }
}

impl Shell {
    /// Test fixtures borrow the same Link that the real area dispatches through.
    pub(crate) fn fixture_link(&self) -> &Link {
        self.link.as_ref().expect("fixture has an actual test Link")
    }

    pub(crate) fn with_test_link(
        window: &mut Window,
        cx: &mut Context<'_, Self>,
        link: Link,
    ) -> Self {
        let mut shell = Self::without_io(window, cx);
        shell.link = Some(link);
        shell
    }

    /// Apply the persisted Usage opt-out for fixtures asserting an exact Link
    /// request sequence. The normal usage fixtures keep the default sidebar.
    pub(crate) fn fixture_hide_sidebar_usage(&mut self) -> Option<()> {
        use vessel_app_view::prefs::PreferenceChange;
        use vessel_app_view::sidebar::navigation::{
            Builtin, Entries, Item, Key, Section, Visibility,
        };

        let entries = Entries::try_from(vec![Item {
            key: Key::of(Builtin::Usage),
            visible: Visibility::Hidden,
        }])
        .ok()?;
        self.prefs.settings = self
            .prefs
            .settings
            .changed(&PreferenceChange::SidebarNavigation {
                section: Section::Footer,
                entries,
            })
            .ok()?;
        Some(())
    }

    /// Feed a synthetic link event through the same dispatcher as the live app.
    pub(crate) fn receive_test_event(&mut self, event: Event, cx: &mut Context<'_, Self>) {
        self.on_event(event, cx);
    }

    /// Puts `link` in the shell's place and gives back the one it had: a
    /// test set up through the framed fixture takes, on a detached link, a
    /// command whose handling waits on a node's answer (the fixture serves
    /// a call only between commands, so it cannot answer one).
    pub(crate) fn swap_test_link(&mut self, link: Option<Link>) -> Option<Link> {
        std::mem::replace(&mut self.link, link)
    }

    pub(crate) fn without_io(window: &mut Window, cx: &mut Context<'_, Self>) -> Self {
        Self {
            link: None,
            unsent: mpsc::unbounded_channel().0,
            t: vessel_app_view::Lang::En.text(),
            words: Translator::get(ENGLISH).unwrap(),
            language: crate::language::Language::new(),
            fleet: Fleet::default(),
            route: Route::Draft,
            brand: crate::brand::Brand::default(),
            areas: Areas::with_drafts(
                areas::settings::PreparedGeneral::new(
                    Translator::get(ENGLISH).unwrap(),
                    &Prefs::default().kept,
                ),
                vessel_app_view::composer::drafts::Drafts::default(),
                window,
                cx,
            ),
            prefs: Prefs::default(),
            notice: None,
            notice_detail: None,
            foot_tips: (
                vessel_app_kit::Tooltips::new(),
                std::rc::Rc::new(std::cell::Cell::new(None)),
            ),
            loaded: true,
            arrive_pending: false,
            updates: crate::update_words::UpdateUi::new(Translator::get(ENGLISH).unwrap()),
            sidebar_sheet: None,
        }
    }
}

#[gpui::test]
fn select_triggers_name_the_host_filter_and_settings_field(cx: &mut TestAppContext) {
    init(cx);
    let (shell, cx) = cx.add_window_view(|window, cx| {
        let mut shell = Shell::without_io(window, cx);
        shell.prefs.settings.language =
            vessel_app_view::localization::LanguagePreference::from_tag("en");
        shell.fleet.machines = ["laptop", "build-server"]
            .map(|name| vessel_app_view::Machine {
                connection_epoch: None,
                node: None,
                name: name.to_owned(),
                reach: vessel_app_view::Reach::Online,
                sessions: Vec::new(),
                agents: Vec::new(),
                protocol: None,
                version: None,
            })
            .into();
        shell
    });
    let handle = cx.update(|window, _| window.window_handle());
    assert!(cx.simulate_accessibility_activation(handle));
    for (locale, filter, field) in [
        (ENGLISH, "Filter: All hosts", "Language (English)"),
        (
            Locale::from_tag("ko").unwrap(),
            "필터: 모든 호스트",
            "언어 (English - 영어)",
        ),
    ] {
        shell.update_in(cx, |shell, window, cx| {
            shell.apply_language(Translator::get(locale).unwrap(), window, cx);
            shell.route = Route::Sessions;
            cx.notify();
        });
        assert!(named_button(cx, filter));
        shell.update(cx, |shell, cx| {
            shell.route = Route::Settings;
            shell.areas.settings.section = vessel_app_view::settings::Section::General;
            cx.notify();
        });
        assert!(named_button(cx, field));
    }
}

pub(crate) fn named_button(cx: &mut gpui::VisualTestContext, name: &str) -> bool {
    cx.run_until_parked();
    let tree = cx.update(|window, _| window.debug_a11y_tree_json().unwrap());
    let label = format!(r#""label": "{name}""#);
    tree.replace(['\u{2068}', '\u{2069}'], "")
        .split("\"aria\":")
        .skip(1)
        .filter_map(|node| node.split_once('}').map(|(aria, _)| aria))
        .any(|aria| aria.contains(r#""role": "Button""#) && aria.contains(&label))
}

/// A command queue without a node/runtime task lets area tests supply typed replies.
pub(crate) fn with_commands(
    window: &mut Window,
    cx: &mut Context<'_, Shell>,
) -> (Shell, mpsc::Receiver<Command>) {
    const ROOM: usize = 64;
    let (link, commands) = Link::detached(ROOM).unwrap();
    let mut shell = Shell::without_io(window, cx);
    shell.link = Some(link);
    (shell, commands)
}

pub(crate) fn init(cx: &mut TestAppContext) {
    cx.update(|cx| {
        vessel_app_kit::init(cx, SchemeChoice::Fixed(Scheme::Dark)).unwrap();
    });
}

/// Uses the actual language-change dispatch and real toolkit key handling.
/// `check` also verifies the area's retained query, step or form state.
pub(crate) fn preserves(cx: &mut TestAppContext, setup: Setup, field: Field, check: fn(&Shell)) {
    let (view, cx) = cx.add_window_view(move |window, cx| {
        let shell = cx.new(|cx| {
            let mut shell = Shell::without_io(window, cx);
            setup(&mut shell, window, cx);
            shell
        });
        Probe { shell, field }
    });
    cx.run_until_parked();
    view.update_in(cx, |probe, window, cx| {
        probe.shell.update(cx, |shell, cx| {
            field(shell).clear(window, cx);
            field(shell).focus(window, cx);
        });
    });
    cx.run_until_parked();
    cx.simulate_input("typed ABCDE");
    cx.simulate_keystrokes("left left shift-left");
    cx.run_until_parked();
    view.update_in(cx, |probe, window, cx| {
        probe.shell.update(cx, |shell, cx| {
            assert_eq!(field(shell).text(cx), "typed ABCDE");
            assert!(field(shell).focus_handle(cx).is_focused(window));
            let korean = Translator::get(Locale::from_tag("ko").unwrap()).unwrap();
            shell.apply_language(korean, window, cx);
            assert_eq!(shell.words.locale().tag(), "ko");
            assert_eq!(field(shell).text(cx), "typed ABCDE");
            assert!(field(shell).focus_handle(cx).is_focused(window));
            check(shell);
        });
    });
    cx.run_until_parked();
    // The selected C must be replaced in place. Moving/resetting the caret,
    // losing the selection or moving focus yields a different full value.
    cx.simulate_input("X");
    cx.run_until_parked();
    view.update_in(cx, |probe, window, cx| {
        probe.shell.read_with(cx, |shell, cx| {
            assert_eq!(field(shell).text(cx), "typed ABXDE");
            assert!(field(shell).focus_handle(cx).is_focused(window));
        });
    });
}

/// The kit's close button and back arrow are announced in the person's
/// language (TRACKER 782).
#[gpui::test]
fn the_kits_wordless_controls_follow_the_language(cx: &mut TestAppContext) {
    init(cx);
    let (shell, cx) = cx.add_window_view(Shell::without_io);
    shell.update_in(cx, |shell, window, cx| {
        let korean = Translator::get(Locale::from_tag("ko").unwrap()).unwrap();
        shell.apply_language(korean, window, cx);
        let names = vessel_app_kit::control_names(cx);
        assert_eq!(names.close.as_ref(), "닫기");
        assert_eq!(names.back.as_ref(), "뒤로");
        shell.apply_language(Translator::get(ENGLISH).unwrap(), window, cx);
        let names = vessel_app_kit::control_names(cx);
        assert_eq!(names.close.as_ref(), "Close");
        assert_eq!(names.back.as_ref(), "Back");
    });
}
