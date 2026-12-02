//! The actual header draws shared chrome and keeps its original action target.
use super::*;
use crate::areas::session::Open;
use crate::routes::Route;
use crate::shell::language_tests;
use gpui::{AppContext as _, Modifiers, Render, TestAppContext};
use vessel_app_kit::ui::{Entity, IntoElement, px};
use vessel_app_view::layout::{AgentRole, OpenIntent, Placement, Target};
use vessel_proto::SessionId;

mod draft_tabs;

struct Probe(Entity<Shell>);

fn retained_body(
    _shell: &Shell,
    _tokens: &Tokens,
    _window: &mut Window,
    _cx: &mut Context<'_, Shell>,
) -> Div {
    div()
}

impl Render for Probe {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        self.0.update(cx, |shell, cx| {
            let tokens = vessel_app_kit::tokens(cx);
            super::super::draw::frame(shell, retained_body, &tokens, window, cx)
        })
    }
}

fn fixture(window: &mut Window, cx: &mut Context<'_, Probe>) -> Probe {
    Probe(cx.new(|cx| {
        let mut shell = Shell::without_io(window, cx);
        shell.route = Route::Session;
        let session = SessionId::random();
        shell.areas.session.open = Some(Open {
            machine: "isolated".to_owned(),
            session,
            title: "retained".to_owned(),
            agent: "fake".to_owned(),
            structured: true,
            live: true,
            archived_at: None,
            binding: None,
        });
        with_layout(&shell, |layout| {
            let _tab = layout.open(
                Target::Agent(session),
                OpenIntent::Reveal,
                Placement::Focused,
                AgentRole::Unknown,
                LayoutMode::SplitPanes,
            )?;
            Ok(())
        })
        .unwrap();
        shell
    }))
}

fn place(shell: &Shell, control: Control) -> gpui::Bounds<gpui::Pixels> {
    shell.areas.layout.tip_places.borrow()[&(PaneId::MAIN, control)]
        .get()
        .unwrap()
}

#[gpui::test]
fn pointer_header_uses_shared_hitboxes_and_switches_actual_maximize_restore(
    cx: &mut TestAppContext,
) {
    language_tests::init(cx);
    let (probe, cx) = cx.add_window_view(fixture);
    cx.simulate_resize(gpui::size(px(1280.0), px(900.0)));
    cx.run_until_parked();
    probe.read_with(cx, |probe, cx| {
        let shell = probe.0.read(cx);
        assert_eq!(
            place(shell, Control::New).size,
            gpui::size(px(20.0), px(20.0))
        );
        assert!(
            !shell
                .areas
                .layout
                .tip_places
                .borrow()
                .contains_key(&(PaneId::MAIN, Control::Focus))
        );
        // Paseo's "…" while panes can split, in the same 20-point chrome.
        assert_eq!(
            place(shell, Control::More).size,
            gpui::size(px(20.0), px(20.0))
        );
        // Order: + | maximise | … (maximise only with two or more panes).
        assert!(place(shell, Control::New).right() <= place(shell, Control::More).left());
    });
    probe.update(cx, |probe, cx| {
        probe.0.update(cx, |shell, cx| {
            with_layout(shell, |layout| {
                let _pane = layout.split(PaneId::MAIN, Position::Right, LayoutMode::SplitPanes)?;
                layout.focus(PaneId::MAIN)
            })
            .unwrap();
            cx.notify();
        });
    });
    cx.run_until_parked();
    let focus = probe.read_with(cx, |probe, cx| place(probe.0.read(cx), Control::Focus));
    assert_eq!(focus.size, gpui::size(px(20.0), px(20.0)));
    cx.simulate_click(focus.center(), Modifiers::none());
    cx.run_until_parked();
    probe.read_with(cx, |probe, cx| {
        let shell = probe.0.read(cx);
        assert_eq!(
            shell.areas.layout.maximized,
            Some((super::super::key(shell).unwrap(), PaneId::MAIN))
        );
        assert_eq!(Control::Focus.glyph(true), Glyph::PanelMinimize);
        assert_eq!(
            Control::Focus.label(shell, true),
            shell.words.layout().restore()
        );
    });
    let restore = probe.read_with(cx, |probe, cx| place(probe.0.read(cx), Control::Focus));
    cx.simulate_click(restore.center(), Modifiers::none());
    cx.run_until_parked();
    probe.read_with(cx, |probe, cx| {
        let shell = probe.0.read(cx);
        assert!(shell.areas.layout.maximized.is_none());
        assert_eq!(Control::Focus.glyph(false), Glyph::PanelMaximize);
        assert_eq!(
            Control::Focus.label(shell, false),
            shell.words.layout().maximize()
        );
        assert_eq!(
            with_layout(shell, |layout| Ok(layout.root().panes().len())).unwrap(),
            2
        );
    });
}

#[gpui::test]
fn compact_width_draws_no_pane_controls(cx: &mut TestAppContext) {
    language_tests::init(cx);
    let (probe, cx) = cx.add_window_view(fixture);
    cx.simulate_resize(gpui::size(px(390.0), px(844.0)));
    probe.update(cx, |probe, cx| {
        probe.0.update(cx, |shell, cx| {
            // Discard measurements from the initial wide fixture paint before
            // asserting which controls the subsequent compact paint installed.
            shell.areas.layout.tip_places.borrow_mut().clear();
            cx.notify();
        });
    });
    cx.run_until_parked();
    // TRACKER 789: the compact workspace header replaces the tab head, so
    // no pane control ("+" included) is drawn or measured; the switcher's
    // footer has New agent (compact::tests).
    assert!(cx.debug_bounds("layout-main-pane-controls").is_none());
    assert!(cx.debug_bounds("compact-workspace-header").is_some());
    probe.read_with(cx, |probe, cx| {
        assert!(probe.0.read(cx).areas.layout.tip_places.borrow().is_empty());
    });
}

#[gpui::test]
fn retained_header_callback_refuses_changed_original_selection_without_split(
    cx: &mut TestAppContext,
) {
    language_tests::init(cx);
    let (shell, cx) = cx.add_window_view(Shell::without_io);
    shell.update_in(cx, |shell, window, cx| {
        shell.route = Route::Session;
        shell.areas.session.open = Some(Open {
            machine: "isolated".to_owned(),
            session: SessionId::random(),
            title: "retained".to_owned(),
            agent: "fake".to_owned(),
            structured: true,
            live: true,
            archived_at: None,
            binding: None,
        });
        let context = shell.layout_action_context().unwrap();
        let old = PaneAction {
            op: PaneOp::Split(Position::Right),
            pane: PaneId::MAIN,
            context,
            agent: None,
        };
        let _tab = shell
            .layout_open_target(
                old.context.workspace(),
                Target::NewTab,
                OpenIntent::New,
                Placement::Focused,
                window,
                cx,
            )
            .unwrap();
        let before = shell.areas.layout.book.borrow().clone();
        old.run(shell, window, cx);
        assert_eq!(*shell.areas.layout.book.borrow(), before);
        assert!(shell.areas.layout.maximized.is_none());
    });
}

/// Paseo's new-tab menu: the launch catalog in the pane's order, only what
/// starts here enabled; Agent opens the new-agent page.
#[gpui::test]
fn the_new_tab_menu_lists_the_catalog_and_agent_opens_the_new_agent_page(cx: &mut TestAppContext) {
    language_tests::init(cx);
    let (probe, cx) = cx.add_window_view(fixture);
    cx.simulate_resize(gpui::size(px(1280.0), px(900.0)));
    cx.run_until_parked();
    let new = probe.read_with(cx, |probe, cx| place(probe.0.read(cx), Control::New));
    cx.simulate_click(new.center(), Modifiers::none());
    cx.run_until_parked();
    // Below "+" (its start at the button's, moved left as the window edge
    // requires: "+" ends the header near the window's right edge here).
    let first = cx.debug_bounds("menu-row-0").unwrap();
    assert!(first.top() > new.bottom());
    assert!(first.right() <= px(1280.0));
    let launches = cx.update(|window, cx| {
        let shell = probe.read(cx).0.read(cx);
        rows(shell, MenuKind::NewTab, window)
            .iter()
            .map(|(op, item)| (op.clone(), item.disabled))
            .collect::<Vec<_>>()
    });
    {
        assert_eq!(
            launches,
            [
                (Some(PaneOp::Launch(Launch::Agent)), false),
                (Some(PaneOp::Launch(Launch::Terminal)), false),
                (None, true),
                (None, true),
                (None, true),
                (None, true),
                (None, true),
            ]
        );
    }
    cx.simulate_click(first.center(), Modifiers::none());
    cx.run_until_parked();
    probe.read_with(cx, |probe, cx| {
        let shell = probe.0.read(cx);
        assert_eq!(shell.route, Route::Draft);
        assert!(!shell.areas.layout.header_menu.is_open());
    });
}

/// Paseo's "…": a 220-wide menu below the button, its end at the button's,
/// with both splits and their chords; a row splits the pane it was opened on.
#[gpui::test]
fn the_more_menu_splits_the_pane_it_was_opened_on(cx: &mut TestAppContext) {
    language_tests::init(cx);
    let (probe, cx) = cx.add_window_view(fixture);
    cx.simulate_resize(gpui::size(px(1280.0), px(900.0)));
    cx.run_until_parked();
    let more = probe.read_with(cx, |probe, cx| place(probe.0.read(cx), Control::More));
    cx.simulate_click(more.center(), Modifiers::none());
    cx.run_until_parked();
    cx.update(|window, cx| {
        let shell = probe.read(cx).0.read(cx);
        assert_eq!(
            shell
                .areas
                .layout
                .header_menu_for
                .as_ref()
                .map(|menu| menu.kind),
            Some(MenuKind::Split)
        );
        let rows = rows(shell, MenuKind::Split, window);
        assert_eq!(
            rows.iter().map(|(op, _)| op.clone()).collect::<Vec<_>>(),
            [
                Some(PaneOp::Split(Position::Right)),
                Some(PaneOp::Split(Position::Bottom)),
            ]
        );
        assert_eq!(rows[0].1.leading, Some(Glyph::Columns2));
        assert_eq!(rows[1].1.leading, Some(Glyph::Rows2));
        assert_eq!(rows[0].1.shortcut, caps(Action::SplitRight, shell));
    });
    let right = cx.debug_bounds("menu-row-0").unwrap();
    assert!(right.top() > more.bottom());
    cx.simulate_click(right.center(), Modifiers::none());
    cx.run_until_parked();
    probe.read_with(cx, |probe, cx| {
        let shell = probe.0.read(cx);
        assert_eq!(
            with_layout(shell, |layout| Ok(layout.root().panes().len())).unwrap(),
            2
        );
    });
}

/// Paseo's "Terminal profiles" group after the launches: its label, each
/// profile led by its mark (else the terminal glyph), then Edit profiles
/// after a separator (ADR 0117).
#[gpui::test]
fn the_new_tab_menu_lists_the_machines_profiles_under_their_label(cx: &mut TestAppContext) {
    language_tests::init(cx);
    let (probe, cx) = cx.add_window_view(fixture);
    probe.update(cx, |probe, cx| {
        probe.0.update(cx, |shell, _cx| {
            let list = vessel_proto::terminal_profiles::Profiles::shipped().unwrap();
            shell.terminal_profiles_read_as("isolated", list);
        });
    });
    cx.simulate_resize(gpui::size(px(1280.0), px(900.0)));
    cx.run_until_parked();
    let new = probe.read_with(cx, |probe, cx| place(probe.0.read(cx), Control::New));
    cx.simulate_click(new.center(), Modifiers::none());
    cx.run_until_parked();
    let rows = cx.update(|window, cx| {
        let shell = probe.read(cx).0.read(cx);
        rows(shell, MenuKind::NewTab, window)
    });
    let group: Vec<_> = rows.iter().skip(7).collect();
    let labels: Vec<&str> = group.iter().map(|(_, item)| item.label.as_ref()).collect();
    assert_eq!(
        labels,
        [
            "Terminal profiles",
            "Claude Code",
            "Codex",
            "OpenCode",
            "Pi",
            "Edit profiles"
        ]
    );
    assert!(group[0].1.heading && group[0].1.starts_group && group[0].0.is_none());
    assert!(group[1].1.mark.is_some(), "Claude Code's mark");
    assert_eq!(
        group[4].1.leading,
        Some(Glyph::SquareTerminal),
        "Pi has no artwork"
    );
    assert_eq!(group[5].0, Some(PaneOp::Profile(Choice::Edit)));
    assert!(group[5].1.starts_group);
    // The kit draws the label as a heading, not a row.
    assert!(cx.debug_bounds("menu-heading-7").is_some());
    assert!(cx.debug_bounds("menu-row-7").is_none());
}
