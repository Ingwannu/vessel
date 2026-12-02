//! Pointer actions exercise the same history dialog and framed reads as the app.

use gpui::{
    AppContext as _, Entity, IntoElement, Modifiers, Render, TestAppContext, VisualTestContext,
    size,
};
use vessel_app_kit::{Scheme, Tokens};
use vessel_proto::{
    StopReason,
    automation::{RunEnd, RunOutput},
};

use super::*;

struct Probe {
    shell: Entity<Shell>,
}

impl Render for Probe {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        self.shell.update(cx, |shell, cx| {
            render(shell, &Tokens::of(Scheme::Dark), window, false, cx)
                .unwrap_or_else(|| div().into_any_element())
        })
    }
}

#[gpui::test]
fn schedule_history_details_follow_the_exact_run_through_refresh_and_expiry(
    cx: &mut TestAppContext,
) {
    language_tests::init(cx);
    let (link, mut scene) = Scenario::start(&Name::parse("original").unwrap()).unwrap();
    let original = scene.context();
    let (probe, cx) = cx.add_window_view(move |window, cx| Probe {
        shell: cx.new(|cx| {
            let mut shell = Shell::with_test_link(window, cx, link);
            listed_on(&mut shell, false, &original);
            shell
        }),
    });
    cx.simulate_resize(size(px(1280.0), px(900.0)));
    let shell = probe.read_with(cx, |probe, _| probe.shell.clone());
    let session = SessionId::random();
    let first = runs(session).runs.remove(0);
    let mut newer = first.clone();
    newer.number = RunNumber::FIRST.next().unwrap();
    newer.outcome = RunOutcome::Interrupted;
    shell.update_in(cx, |shell, window, cx| {
        let _visit = open_history(shell, window, cx);
        answer(&mut scene, shell, vec![first.clone()], cx);
    });

    click(cx, "history-inspect-run-1");
    shell.read_with(cx, |shell, _| assert_detail(shell, "Running"));
    shell.update(cx, |shell, _| {
        assert_eq!(scene.transcript(shell.fixture_link()).unwrap().len(), 1);
    });
    click(cx, "history-refresh");
    let mut cancelled = first;
    cancelled.outcome = RunOutcome::Finished {
        session,
        end: RunEnd::Turn {
            reason: StopReason::Cancelled,
        },
    };
    shell.update(cx, |shell, cx| {
        answer(&mut scene, shell, vec![newer.clone(), cancelled], cx);
        assert_detail(shell, "Cancelled");
    });

    click(cx, "history-refresh");
    let mut completed = runs(session).runs.remove(0);
    completed.outcome = RunOutcome::Finished {
        session,
        end: RunEnd::Turn {
            reason: StopReason::EndTurn,
        },
    };
    completed.output = Some(RunOutput::try_from("Only this run's reply".to_owned()).unwrap());
    shell.update(cx, |shell, cx| {
        answer(&mut scene, shell, vec![newer.clone(), completed], cx);
        let Some(Inspection::Run(detail)) = &page(shell).inspection else {
            panic!("expected the original run detail");
        };
        assert_eq!(
            detail.output.as_ref().map(|(_, text)| text.as_str()),
            Some("Only this run's reply")
        );
    });
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    assert!(cx.debug_bounds("history-run-output").is_some());

    click(cx, "history-refresh");
    shell.update(cx, |shell, cx| {
        answer(&mut scene, shell, vec![newer.clone()], cx);
        assert_expired(shell, &newer);
    });
    click(cx, "history-back-to-runs");
    shell.read_with(cx, |shell, _| {
        assert!(page(shell).inspection.is_none());
        assert_eq!(page(shell).runs[0].number.get(), 2);
        assert_eq!(shell.areas.schedules.data.history.inspected_number(), None);
    });
    shell.update(cx, |shell, _| {
        assert_eq!(scene.transcript(shell.fixture_link()).unwrap().len(), 4);
    });
}

fn assert_expired(shell: &Shell, retained: &ScheduleRun) {
    let history = &shell.areas.schedules.data.history;
    assert_eq!(history.body(), Some(Body::Content));
    assert_eq!(history.runs(), std::slice::from_ref(retained));
    assert_eq!(history.inspected_number(), Some(RunNumber::FIRST));

    let inspection = &page(shell).inspection;
    let Some(Inspection::Missing(label)) = inspection else {
        panic!("expected the selected run to be missing, got {inspection:?}");
    };
    // Fluent isolates the interpolated number. Assert the words as displayed.
    assert_eq!(
        label.replace(['\u{2068}', '\u{2069}'], ""),
        "Run 1 is no longer in the available history."
    );
}

fn assert_detail(shell: &Shell, outcome: &str) {
    let page = page(shell);
    let Some(Inspection::Run(detail)) = &page.inspection else {
        panic!("expected a selected run");
    };
    assert_eq!(detail.number, RunNumber::FIRST);
    assert!(detail.due.starts_with("Due "));
    assert_eq!(detail.trigger.as_ref(), "Scheduled run");
    assert!(
        page.runs
            .iter()
            .any(|run| run.number == detail.number && run.outcome.as_ref() == outcome)
    );
}

fn page(shell: &Shell) -> &Page {
    shell
        .areas
        .schedules
        .data
        .history_cache
        .as_ref()
        .unwrap()
        .as_ref()
        .unwrap()
}

fn answer(
    scene: &mut Scenario,
    shell: &mut Shell,
    runs: Vec<ScheduleRun>,
    cx: &mut Context<'_, Shell>,
) {
    assert_eq!(
        shell.areas.schedules.data.history.body(),
        Some(Body::Loading)
    );
    let call = scene.request(shell.fixture_link()).unwrap();
    let Call::ListRuns(ask) = call else {
        panic!("expected a history read, got {call:?}");
    };
    assert_eq!(
        Some(ask.schedule),
        shell.areas.schedules.data.history.schedule()
    );
    scene
        .reply(
            shell.fixture_link(),
            Outcome::Ok(Reply::ListRuns(RunList { runs })),
        )
        .unwrap();
    let answer = event(scene, shell, |event| {
        let Event::Schedules(answer) = event else {
            return None;
        };
        Some(answer)
    });
    shell.schedules_answer(answer, cx);
}

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    let target = cx.debug_bounds(selector).expect("rendered history control");
    cx.simulate_click(target.center(), Modifiers::none());
    cx.run_until_parked();
}
