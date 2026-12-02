use gpui::{
    AppContext as _, Entity, FocusHandle, KeyDownEvent, KeyUpEvent, Keystroke, Render,
    Subscription, TestAppContext, VisualTestContext, WindowOptions, size,
};
use tokio::sync::mpsc::Receiver;
use vessel_app_kit::{
    Scheme, Tokens,
    ui::{Context, InteractiveElement as _, ParentElement as _, Styled as _, Window, div, px},
};
use vessel_app_link::{
    Command, Event, Link, Prefs,
    usage::{Answer, Ask},
};
use vessel_app_view::board::{Machine, Reach};
use vessel_app_view::connection::ConnectionContext;
use vessel_app_view::connection::ConnectionEpochs;
use vessel_app_view::devices::MachineKey;
use vessel_app_view::usage::{
    Inventory, InventoryRefresh, InventorySurface, PinSelection, ReadRequest,
};
use vessel_proto::conversation::FiniteNumber;
use vessel_proto::limits::{ExternalLookup, LimitPercent};
use vessel_proto::usage::CostVisibility;
use vessel_proto::usage_reports::{
    AvailableUsageReport, ReportSourceDescriptors, ReportSourceFailures, SourceReportEntry,
    SourceReportState, SuccessfulUsageReport, UsageReports, UsageSummary, UsageWindow,
};
use vessel_proto::{NodeId, PROTOCOL_VERSION};

use crate::shell::Shell;
use crate::shell::language_tests;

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
            let tokens = Tokens::of(Scheme::Dark);
            let reports = shell
                .areas
                .usage
                .inventory
                .phase()
                .observation()
                .and_then(Inventory::source_reports)
                .unwrap();
            div()
                .flex()
                .flex_col()
                .w(px(560.0))
                .child(div().id("start").track_focus(&start).child("Start"))
                .children(
                    reports
                        .reports
                        .as_slice()
                        .iter()
                        .flat_map(|entry| {
                            available(entry)
                                .windows
                                .as_slice()
                                .iter()
                                .map(move |window| (entry, window))
                        })
                        .map(|(entry, window)| {
                            super::super::source_windows::render(
                                shell, entry, window, false, &tokens, cx,
                            )
                        })
                        .collect::<Vec<_>>(),
                )
                .children(super::super::sidebar::sidebar_summary(
                    shell, &tokens, window, cx,
                ))
        })
    }
}

fn available(entry: &SourceReportEntry) -> &AvailableUsageReport {
    let SourceReportState::Available { observed } = &entry.state else {
        panic!("the test provides an available quota report");
    };
    &observed.report
}

fn report(source: &str, used: f64) -> SourceReportEntry {
    let window = UsageWindow {
        id: "weekly".parse().unwrap(),
        label: "Weekly".parse().unwrap(),
        short_label: None,
        summary: UsageSummary::Included,
        used: Some(LimitPercent::reported(FiniteNumber::new(used).unwrap())),
        remaining: None,
        resets_at: None,
        runs_out_at: None,
        shortfall: None,
        tone: None,
    };
    SourceReportEntry::new(
        format!("{source}:fixture").parse().unwrap(),
        source.parse().unwrap(),
        None,
        None,
        Some("Fixture account".parse().unwrap()),
        SourceReportState::Available {
            observed: SuccessfulUsageReport {
                at: chrono::DateTime::UNIX_EPOCH,
                report: AvailableUsageReport {
                    windows: vec![window].try_into().unwrap(),
                    ..Default::default()
                },
            },
        },
    )
}

fn usage_host(shell: &mut Shell) -> ConnectionContext {
    let host = ConnectionEpochs::default()
        .admit(MachineKey::from_book("fixture"), NodeId::random())
        .unwrap();
    shell.fleet.machines.push(Machine {
        name: "fixture".to_owned(),
        reach: Reach::Online,
        node: Some(host.node()),
        connection_epoch: Some(host.epoch()),
        sessions: Vec::new(),
        agents: Vec::new(),
        protocol: Some(PROTOCOL_VERSION),
        version: None,
    });
    host
}

fn inventory(alpha: f64, beta: f64) -> Inventory {
    Inventory::Sources {
        reports: UsageReports {
            at: chrono::DateTime::UNIX_EPOCH,
            policy: ExternalLookup::On,
            cost_visibility: CostVisibility::Permitted,
            sources: ReportSourceDescriptors::default(),
            reports: vec![report("alpha", alpha), report("beta", beta)]
                .try_into()
                .unwrap(),
            source_failures: ReportSourceFailures::default(),
        },
        refresh_problem: None,
    }
}

fn show_reports(shell: &mut Shell, window: &mut Window, cx: &mut Context<'_, Shell>) {
    let host = usage_host(shell);
    shell.usage_show_sidebar(true, window, cx);
    shell.prefs.settings.usage.pins = PinSelection::explicit(Vec::new());
    shell.areas.usage.connection = Some(host.clone());
    let inventory = inventory(31.0, 86.0);
    let request = shell.areas.usage.inventory.request(host.clone()).unwrap();
    shell.usage_answer(
        Answer::Accounts {
            surface: InventorySurface::Accounts,
            request,
            result: Ok(inventory.clone()),
        },
        cx,
    );
    let request = shell.areas.usage.summary.request(host).unwrap();
    shell.usage_answer(
        Answer::Accounts {
            surface: InventorySurface::Summary,
            request,
            result: Ok(inventory),
        },
        cx,
    );
}

fn saved(commands: &mut Receiver<Command>) -> Box<Prefs> {
    std::iter::from_fn(|| commands.try_recv().ok())
        .find_map(|command| {
            if let Command::SavePrefs(prefs) = command {
                Some(prefs)
            } else {
                None
            }
        })
        .unwrap()
}

fn pin_keys(prefs: &Prefs) -> Vec<(&str, &str)> {
    prefs
        .settings
        .usage
        .pins
        .effective(&[])
        .iter()
        .map(|pin| (pin.source.as_str(), pin.window.as_str()))
        .collect()
}

fn press(cx: &mut VisualTestContext, key: &'static str) {
    // GPUI's focused div registers its click handlers when painted. It
    // activates on key-up only if key-down came from the same focus generation.
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let keystroke = Keystroke::parse(key).unwrap();
    cx.simulate_event(KeyDownEvent {
        keystroke: keystroke.clone(),
        is_held: false,
        prefer_character_input: false,
    });
    cx.simulate_event(KeyUpEvent { keystroke });
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

#[gpui::test]
fn keyboard_quota_pins_save_exact_sources_and_update_the_visible_summary(cx: &mut TestAppContext) {
    language_tests::init(cx);
    let (link, mut commands) = Link::detached(16).unwrap();
    let start = cx.update(|cx| cx.focus_handle().tab_stop(true));
    let probe_start = start.clone();
    let window = cx.update(|cx| {
        cx.open_window(WindowOptions::default(), move |window, cx| {
            let shell = cx.new(|cx| {
                let mut shell = Shell::with_test_link(window, cx, link);
                show_reports(&mut shell, window, cx);
                shell
            });
            let probe = cx.new(|cx| Probe {
                _redraw: cx.observe(&shell, |_, _, cx| cx.notify()),
                shell,
                start: probe_start,
            });
            vessel_app_kit::root(probe, window, cx)
        })
        .unwrap()
    });
    let cx = VisualTestContext::from_window(window.into(), cx).into_mut();
    let _visibility = saved(&mut commands);
    cx.simulate_resize(size(px(700.0), px(500.0)));
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.activate_window();
        start.focus(window, cx);
    });
    cx.run_until_parked();

    press(cx, "tab");
    press(cx, "space");
    assert_eq!(pin_keys(&saved(&mut commands)), [("alpha", "weekly")]);
    assert!(
        cx.debug_bounds("sidebar-usage-window-alpha-weekly-0-31%")
            .is_some()
    );
    assert!(
        cx.debug_bounds("sidebar-usage-window-beta-weekly-1-86%")
            .is_none()
    );

    press(cx, "tab");
    press(cx, "enter");
    assert_eq!(
        pin_keys(&saved(&mut commands)),
        [("alpha", "weekly"), ("beta", "weekly")]
    );
    assert!(
        cx.debug_bounds("sidebar-usage-window-beta-weekly-1-86%")
            .is_some()
    );

    press(cx, "space");
    assert_eq!(pin_keys(&saved(&mut commands)), [("alpha", "weekly")]);
    assert!(
        cx.debug_bounds("sidebar-usage-window-alpha-weekly-0-31%")
            .is_some()
    );
    assert!(
        cx.debug_bounds("sidebar-usage-window-beta-weekly-1-86%")
            .is_none()
    );
}

fn summary_read(commands: &mut Receiver<Command>) -> Option<ReadRequest<ConnectionContext>> {
    std::iter::from_fn(|| commands.try_recv().ok()).find_map(|command| {
        if let Command::Usage(Ask::Accounts {
            surface: InventorySurface::Summary,
            request,
            refresh,
        }) = command
        {
            assert_eq!(refresh, InventoryRefresh::Cached);
            Some(request)
        } else {
            None
        }
    })
}

fn send_summary(
    shell: &mut Shell,
    request: ReadRequest<ConnectionContext>,
    inventory: Inventory,
    cx: &mut Context<'_, Shell>,
) {
    shell.receive_test_event(
        Event::Usage(Answer::Accounts {
            surface: InventorySurface::Summary,
            request,
            result: Ok(inventory),
        }),
        cx,
    );
}

#[gpui::test]
fn sidebar_usage_refreshes_visible_pins_without_the_modal_and_stops_when_hidden(
    cx: &mut TestAppContext,
) {
    language_tests::init(cx);
    let (link, mut commands) = Link::detached(64).unwrap();
    let (shell, cx) = cx.add_window_view(move |window, cx| {
        let mut shell = Shell::with_test_link(window, cx, link);
        let _host = usage_host(&mut shell);
        shell.loaded = true;
        shell.prefs.settings.usage.card_order = vec!["beta:fixture".parse().unwrap()];
        shell
    });
    cx.simulate_resize(size(px(1280.0), px(900.0)));
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    let first = summary_read(&mut commands).unwrap();
    shell.update(cx, |shell, cx| {
        send_summary(shell, first, inventory(31.0, 86.0), cx);
    });
    cx.run_until_parked();
    assert!(
        cx.debug_bounds("sidebar-usage-window-beta-weekly-0-86%")
            .is_some()
    );
    assert!(
        cx.debug_bounds("sidebar-usage-window-alpha-weekly-1-31%")
            .is_some()
    );
    assert!(shell.read_with(cx, |shell, _| shell.areas.usage.modal.current().is_none()));

    cx.executor()
        .advance_clock(super::super::clock::SUMMARY_READ_EVERY);
    cx.run_until_parked();
    let later = summary_read(&mut commands).unwrap();
    cx.executor()
        .advance_clock(super::super::clock::SUMMARY_READ_EVERY);
    cx.run_until_parked();
    assert!(
        summary_read(&mut commands).is_none(),
        "one request in flight"
    );
    shell.update(cx, |shell, cx| {
        send_summary(shell, later, inventory(38.0, 91.0), cx);
    });
    cx.run_until_parked();
    assert!(
        cx.debug_bounds("sidebar-usage-window-beta-weekly-0-91%")
            .is_some()
    );
    assert!(
        cx.debug_bounds("sidebar-usage-window-alpha-weekly-1-38%")
            .is_some()
    );
    assert!(shell.read_with(cx, |shell, _| shell.areas.usage.modal.current().is_none()));

    shell.update_in(cx, Shell::toggle_sidebar);
    cx.run_until_parked();
    assert!(
        cx.debug_bounds("sidebar-usage-window-beta-weekly-0-91%")
            .is_none()
    );
    cx.executor()
        .advance_clock(super::super::clock::SUMMARY_READ_EVERY);
    cx.run_until_parked();
    assert!(
        summary_read(&mut commands).is_none(),
        "hidden sidebar does not poll"
    );

    shell.update_in(cx, |shell, window, cx| {
        shell.usage_show_sidebar(false, window, cx);
        shell.toggle_sidebar(window, cx);
    });
    cx.run_until_parked();
    assert!(
        summary_read(&mut commands).is_none(),
        "saved Usage opt-out wins over the visible sidebar"
    );
    cx.executor()
        .advance_clock(super::super::clock::SUMMARY_READ_EVERY);
    cx.run_until_parked();
    assert!(summary_read(&mut commands).is_none());
}
