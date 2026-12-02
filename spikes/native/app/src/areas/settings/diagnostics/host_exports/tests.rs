//! Drive a report over a framed fixture and use the GPUI test clipboard.

use gpui::TestAppContext;
use vessel_app_kit::ui::ClipboardItem;
use vessel_app_link::{Event, testing::Scenario};
use vessel_app_view::diagnostics::{AppFacts, Renderer};
use vessel_app_view::machine_book::Name;
use vessel_app_view::{Machine, Reach};
use vessel_proto::diagnostics::{
    DiagnosticArch, DiagnosticBinding, DiagnosticHome, DiagnosticListeners, DiagnosticLocalKind,
    DiagnosticNode, DiagnosticOs, DiagnosticProcess, DiagnosticReportFields, DiagnosticSection,
    DiagnosticUnavailable,
};
use vessel_proto::{Call, DurationMs, NodeState, Outcome, PROTOCOL_VERSION, Reply};

use super::*;
use crate::shell::language_tests;

const APP_CANARY: &str = "synthetic-app-only";
const CLIPBOARD_MARKER: &str = "synthetic-before-copy";

fn report_for(context: &ConnectionContext) -> DiagnosticReport {
    let at = chrono::DateTime::UNIX_EPOCH;
    DiagnosticReport::try_from(DiagnosticReportFields {
        collected_at: at,
        node: DiagnosticNode {
            id: context.node(),
            version: Some("0.0.0".parse().unwrap()),
            os: DiagnosticOs::Linux,
            arch: DiagnosticArch::X86_64,
            state: NodeState::Serving,
            uptime: DurationMs::from_duration(std::time::Duration::ZERO),
            home: DiagnosticHome::Redacted,
        },
        process: DiagnosticSection::Available {
            at,
            value: DiagnosticProcess {
                pid: 4242_u32.try_into().unwrap(),
                parent: None,
                memory: unavailable(),
            },
        },
        store: unavailable(),
        agents: unavailable(),
        sessions: unavailable(),
        listeners: DiagnosticSection::Available {
            at,
            value: DiagnosticListeners {
                local_kind: DiagnosticLocalKind::Socket,
                local: DiagnosticBinding::Bound,
                direct: DiagnosticBinding::Disabled,
            },
        },
        relays: unavailable(),
        recent_failures: unavailable(),
        more: None,
    })
    .unwrap()
}

fn unavailable<T>() -> DiagnosticSection<T> {
    DiagnosticSection::Unavailable {
        reason: DiagnosticUnavailable::NotChecked,
    }
}

fn fixture_facts() -> AppFacts {
    AppFacts {
        collected_at: "2026-11-18T21:00:00Z".to_owned(),
        label: APP_CANARY.into(),
        platform: "fixture".into(),
        renderer: Renderer::Unknown,
        preferences: "fixture".into(),
        log: None,
        home: None,
    }
}

#[gpui::test]
fn per_host_diagnostic_copy_rechecks_original_lease(cx: &mut TestAppContext) {
    language_tests::init(cx);
    let (link, mut scene) = Scenario::start(&Name::parse("fixture").unwrap()).unwrap();
    let context = scene.context();
    let (shell, cx) = cx.add_window_view(move |window, cx| Shell::with_test_link(window, cx, link));
    shell.update_in(cx, |shell, window, cx| {
        shell.route = Route::Settings;
        let mut machine = Machine::unreachable("fixture".into(), "fixture");
        machine.reach = Reach::Online;
        machine.node = Some(context.node());
        machine.connection_epoch = Some(context.epoch());
        machine.protocol = Some(PROTOCOL_VERSION);
        shell.fleet.machines = vec![machine];
        shell.begin_diagnostic(fixture_facts(), window, cx);
        let report = report_for(&context);
        let expected = text::report(&report);
        let ticket = receive_report(shell, &mut scene, report);

        shell.copy_host_diagnostic(ticket, cx);
        assert!(!expected.contains(APP_CANARY));
        assert_eq!(
            cx.read_from_clipboard().unwrap().text().as_deref(),
            Some(expected.as_str())
        );

        cx.write_to_clipboard(ClipboardItem::new_string(CLIPBOARD_MARKER.into()));
        scene.retire(shell.fixture_link()).unwrap();
        shell.copy_host_diagnostic(ticket, cx);
        assert_eq!(
            cx.read_from_clipboard().unwrap().text().as_deref(),
            Some(CLIPBOARD_MARKER)
        );
        scene.close(shell.fixture_link()).unwrap();
    });
}

fn receive_report(shell: &mut Shell, scene: &mut Scenario, report: DiagnosticReport) -> Ticket {
    assert!(matches!(
        scene.request(shell.fixture_link()).unwrap(),
        Call::Diagnostics(_)
    ));
    scene
        .reply(
            shell.fixture_link(),
            Outcome::Ok(Reply::Diagnostics(report)),
        )
        .unwrap();
    for _ in 0..32 {
        if let Event::Diagnostics(answer) = scene.event(shell.fixture_link()).unwrap() {
            let ticket = answer.ticket;
            shell.diagnostics_answer(answer);
            return ticket;
        }
    }
    panic!("diagnostic event did not arrive within the fixture's event budget");
}
