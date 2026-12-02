//! The wide bar's workspace "…" (TRACKER 795): right after the title group
//! in Paseo's large square chrome, opening the shared Workspace actions.
use super::*;
use crate::areas::session::Open;
use crate::routes::Route;
use crate::shell::language_tests;
use gpui::{AppContext as _, Modifiers, Render, TestAppContext};
use tokio::sync::mpsc;
use vessel_app_kit::ui::{Entity, InteractiveElement as _, IntoElement};
use vessel_app_link::Command;
use vessel_app_link::workspace::Ask;
use vessel_app_view::layout::Target;
use vessel_proto::SessionId;

struct Probe(Entity<Shell>, String, mpsc::Receiver<Command>);

impl Render for Probe {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let title = self.1.clone();
        self.0.update(cx, |shell, cx| {
            let tokens = vessel_app_kit::tokens(cx);
            div()
                .size_full()
                .child(
                    div()
                        .w_full()
                        .debug_selector(|| "session-bar".to_owned())
                        .child(crate::areas::conversation::bar(
                            shell,
                            title.clone(),
                            "laptop · Claude Code".to_owned(),
                            &tokens,
                            window,
                            cx,
                        )),
                )
                .children(overlay(shell, &tokens, window, cx))
        })
    }
}

fn fixture(window: &mut Window, cx: &mut Context<'_, Probe>) -> Probe {
    titled("Fix the cart", window, cx)
}

fn titled(title: &str, window: &mut Window, cx: &mut Context<'_, Probe>) -> Probe {
    let shown = title.to_owned();
    let mut commands = None;
    let shell = cx.new(|cx| {
        let (mut shell, queue) = language_tests::with_commands(window, cx);
        commands = Some(queue);
        shell.route = Route::Session;
        shell.areas.session.open = Some(Open {
            machine: "laptop".to_owned(),
            session: SessionId::random(),
            title: "Fix the cart".to_owned(),
            agent: "Claude Code".to_owned(),
            structured: true,
            live: true,
            archived_at: None,
            binding: None,
        });
        shell
    });
    Probe(shell, shown, commands.unwrap())
}

#[gpui::test]
fn selecting_scripts_reads_the_current_sessions_checkout(cx: &mut TestAppContext) {
    language_tests::init(cx);
    let (probe, cx) = cx.add_window_view(fixture);
    cx.simulate_resize(gpui::size(px(1280.0), px(800.0)));
    cx.run_until_parked();
    let dots = cx.debug_bounds("workspace-actions-button").unwrap();
    cx.simulate_click(dots.center(), Modifiers::none());
    cx.run_until_parked();
    let scripts = cx.debug_bounds("menu-row-2").unwrap();
    cx.simulate_click(scripts.center(), Modifiers::none());
    cx.run_until_parked();
    probe.update(cx, |probe, cx| {
        let sent = std::iter::from_fn(|| probe.2.try_recv().ok()).find_map(|command| {
            if let Command::Workspace {
                machine,
                ask: Ask::Scripts(ask),
            } = command
            {
                Some((machine, ask))
            } else {
                None
            }
        });
        let (machine, ask) = sent.expect("Scripts asks the node to read the selected checkout");
        let shell = probe.0.read(cx);
        let key = super::super::current_key(shell).unwrap();
        assert_eq!(machine, "laptop");
        assert_eq!(
            ask.session,
            shell.areas.session.open.as_ref().unwrap().session
        );
        assert!(super::super::read_layout(shell, &key, |layout| {
            layout.tabs().any(|tab| tab.target() == &Target::Scripts)
        }));
    });
}

#[gpui::test]
fn the_wide_bar_has_the_workspace_dots_after_its_title_in_the_large_chrome(
    cx: &mut TestAppContext,
) {
    language_tests::init(cx);
    let (probe, cx) = cx.add_window_view(fixture);
    cx.simulate_resize(gpui::size(px(1280.0), px(800.0)));
    cx.run_until_parked();
    let bar = cx.debug_bounds("session-bar").unwrap();
    let dots = cx.debug_bounds("workspace-actions-button").unwrap();
    // Paseo's large chrome on a wide window: 26 square.
    assert_eq!(dots.size, gpui::size(px(26.0), px(26.0)));
    // Right after the title group, not at the bar's end.
    assert!(dots.right() < bar.center().x, "{dots:?} in {bar:?}");
    cx.simulate_click(dots.center(), Modifiers::none());
    cx.run_until_parked();
    probe.read_with(cx, |probe, cx| {
        let shell = probe.0.read(cx);
        assert!(shell.areas.layout.workspace_menu.menu.is_open());
        // The shared builder: the compact "…" lists the same rows.
        let words = shell.words.layout();
        let labels: Vec<String> = items(shell)
            .iter()
            .map(|item| item.label.to_string())
            .collect();
        assert_eq!(
            labels,
            [
                words.copy_workspace_path(),
                shell.words.history().title(),
                shell.words().labels().scripts_and_services,
            ]
        );
        assert!(items(shell).iter().all(|item| item.leading.is_some()));
    });
}

/// The test text system lays every character out one em wide (14 × 0.6).
const CHARACTER: f32 = 8.4;

#[gpui::test]
fn a_prompt_cut_title_has_room_and_shows_whole(cx: &mut TestAppContext) {
    language_tests::init(cx);
    // The node's prompt title is its first line cut at
    // `SessionTitle::FROM_PROMPT_CHARS` (60 since protocol 30, Paseo's
    // provisional title, create-agent-title.ts), with no ellipsis. The bar
    // has room for more: 80 characters are shown whole, not clipped.
    let prompt = "x".repeat(80);
    let (_probe, cx) = cx.add_window_view(|window, cx| titled(&prompt, window, cx));
    cx.simulate_resize(gpui::size(px(1280.0), px(800.0)));
    cx.run_until_parked();
    let title = cx.debug_bounds("session-title-text").unwrap();
    let whole = CHARACTER.mul_add(80.0, -1.0);
    assert!(title.size.width >= px(whole), "{title:?}");
}

#[gpui::test]
fn a_title_longer_than_the_bar_shrinks_and_keeps_the_dots_inside(cx: &mut TestAppContext) {
    language_tests::init(cx);
    // Its box shrinks (its text ends in "…"), and the "…" stays in the bar.
    let long = "x".repeat(200);
    let (_probe, cx) = cx.add_window_view(|window, cx| titled(&long, window, cx));
    cx.simulate_resize(gpui::size(px(1280.0), px(800.0)));
    cx.run_until_parked();
    let bar = cx.debug_bounds("session-bar").unwrap();
    let title = cx.debug_bounds("session-title-text").unwrap();
    let dots = cx.debug_bounds("workspace-actions-button").unwrap();
    assert!(
        title.size.width < px(CHARACTER.mul_add(200.0, 0.0)),
        "{title:?}"
    );
    assert!(title.right() <= dots.left(), "{title:?} {dots:?}");
    assert!(dots.right() <= bar.right(), "{dots:?} {bar:?}");
}

/// The terminal profiles group follows the workspace actions on a compact
/// window only, as Paseo's phone menu (its desktop menu has none).
#[gpui::test]
fn the_profile_group_is_in_the_compact_menu_only(cx: &mut TestAppContext) {
    language_tests::init(cx);
    let (probe, cx) = cx.add_window_view(fixture);
    probe.update(cx, |probe, cx| {
        probe.0.update(cx, |shell, _cx| {
            let list = vessel_proto::terminal_profiles::Profiles::shipped().unwrap();
            shell.terminal_profiles_read_as("laptop", list);
        });
    });
    cx.simulate_resize(gpui::size(px(1280.0), px(800.0)));
    cx.run_until_parked();
    let dots = cx.debug_bounds("workspace-actions-button").unwrap();
    cx.simulate_click(dots.center(), Modifiers::none());
    cx.run_until_parked();
    assert!(cx.debug_bounds("menu-row-1").is_some());
    assert!(cx.debug_bounds("menu-heading-3").is_none());
    cx.simulate_keystrokes("escape");
    cx.simulate_resize(gpui::size(px(390.0), px(844.0)));
    cx.run_until_parked();
    probe.update_in(cx, |probe, window, cx| {
        probe.0.update(cx, |shell, cx| {
            shell.open_workspace_menu(gpui::point(px(20.0), px(20.0)), window, cx);
        });
    });
    cx.run_until_parked();
    assert!(cx.debug_bounds("menu-heading-3").is_some());
    // Claude Code, Codex, OpenCode, Pi, then Edit profiles.
    assert!(cx.debug_bounds("menu-row-8").is_some());
}
