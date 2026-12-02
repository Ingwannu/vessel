//! Reveal the actual alert at compact width and refuse an old host action.

use gpui::{Modifiers, TestAppContext, size};

use super::*;

#[gpui::test]
fn compact_host_details_reveal_only_the_selected_offline_machine(cx: &mut TestAppContext) {
    crate::shell::language_tests::init(cx);
    let (shell, cx) = cx.add_window_view(Shell::without_io);
    cx.simulate_resize(size(px(390.0), px(844.0)));
    let first = MachineKey::from_book("studio");
    shell.update_in(cx, |shell, window, cx| {
        shell.fleet.machines = vec![
            Machine::unreachable(first.as_str().to_owned(), "synthetic connection refused"),
            Machine::unreachable("workshop".to_owned(), "synthetic host unavailable"),
        ];
        shell.open_settings(Some(Section::Overview), window, cx);
    });
    cx.run_until_parked();
    assert!(cx.debug_bounds(REASON).is_none());
    let button = cx.debug_bounds(DETAILS).unwrap();
    assert!(button.size.height >= px(TOUCH_TARGET));
    cx.simulate_click(button.center(), Modifiers::default());
    cx.run_until_parked();
    assert!(cx.debug_bounds(REASON).is_some());

    shell.update_in(cx, |shell, _, cx| {
        shell.areas.settings.machine = Some("workshop".to_owned());
        assert!(!toggle_detail(shell, &first, Section::Overview));
        shell.settings_section(Section::Connections, cx);
    });
    cx.run_until_parked();
    assert!(cx.debug_bounds(REASON).is_none());
    let button = cx.debug_bounds(DETAILS).unwrap();
    cx.simulate_click(button.center(), Modifiers::default());
    cx.run_until_parked();
    assert!(cx.debug_bounds(REASON).is_some());
    shell.update_in(cx, |shell, _, _| {
        assert_eq!(
            shell.areas.settings.overview.detail_for,
            Some(MachineKey::from_book("workshop"))
        );
    });
    let button = cx.debug_bounds(DETAILS).unwrap();
    cx.simulate_click(button.center(), Modifiers::default());
    cx.run_until_parked();
    assert!(cx.debug_bounds(REASON).is_none());
}
