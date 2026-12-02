//! The preset control speaks the same field and selection the form displays.
use chrono::{DateTime, NaiveDateTime, TimeDelta, Utc};
use gpui::{AppContext as _, Entity, IntoElement, Render, TestAppContext, size};
use vessel_app_kit::{
    Scheme, Tokens,
    ui::{Context, Window, px},
};
use vessel_app_view::{
    connection::{ConnectionEpochs, MachineKey},
    localization::{Date, ENGLISH, Translator},
    schedules::{
        editor::{
            cadence::Choice,
            io::{Ask, Form, Targets, Value},
        },
        load::Tickets,
        locale,
    },
};
use vessel_proto::{
    NodeId, Scope,
    automation::{PreviewCount, PreviewSchedule, SchedulePreview},
};

use super::{Draft, Route, Shell, draw};
use crate::shell::language_tests::{init, named_button};

struct Probe {
    shell: Entity<Shell>,
}

impl Render for Probe {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        self.shell.update(cx, |shell, cx| {
            draw::render(shell, &Tokens::of(Scheme::Dark), window, false, cx)
                .expect("open schedule form")
        })
    }
}

#[gpui::test]
fn cadence_button_announces_its_field_and_current_choice(cx: &mut TestAppContext) {
    init(cx);
    let (probe, cx) = cx.add_window_view(|window, cx| Probe {
        shell: cx.new(|cx| {
            let mut shell = Shell::without_io(window, cx);
            shell.route = Route::Schedules;
            let connection = ConnectionEpochs::default()
                .admit(MachineKey::from_book("laptop"), NodeId::random())
                .unwrap();
            let mut draft = Draft::create(Some(&"UTC".parse().unwrap()));
            draft.cadence.select(Choice::Daily);
            shell.schedule_form_open(connection, draft, false, window, cx);
            shell
        }),
    });
    cx.simulate_resize(size(px(1280.0), px(900.0)));
    let handle = cx.update(|window, _| window.window_handle());
    assert!(cx.simulate_accessibility_activation(handle));
    cx.update(|window, _| window.refresh());
    assert!(named_button(cx, "Cadence (Daily 9:00)"));
    probe.update(cx, |probe, cx| {
        probe.shell.update(cx, |shell, cx| {
            shell
                .areas
                .schedules
                .editor
                .model
                .as_mut()
                .unwrap()
                .draft
                .cadence
                .set_expression("15 10 * * 6".to_owned());
            cx.notify();
        });
    });
    cx.update(|window, _| window.refresh());
    assert!(named_button(cx, "Cadence (Custom cron)"));
}

#[test]
fn cadence_preview_uses_the_rule_zone_across_daylight_saving() {
    let catalog = Translator::get(ENGLISH).unwrap();
    let mut tickets = Tickets::default();
    let mut form = forecast_form(&mut tickets);
    for (rule_zone, returned_run, wall_clock, displayed_zone) in [
        (
            "America/New_York",
            "2026-03-07T14:00:00Z",
            "2026-03-07T09:00:00",
            "America/New_York",
        ),
        (
            "America/New_York",
            "2026-03-08T13:00:00Z",
            "2026-03-08T09:00:00",
            "America/New_York",
        ),
        (
            "Example/Unbundled",
            "2026-03-08T13:00:00Z",
            "2026-03-08T13:00:00",
            "UTC",
        ),
    ] {
        form.draft.cadence.set_zone(rule_zone.to_owned());
        let cadence = form.draft.cadence.checked().unwrap().clone();
        let run = returned_run.parse::<DateTime<Utc>>().unwrap();
        let after = run.checked_sub_signed(TimeDelta::hours(1)).unwrap();
        let preview = form
            .issue(
                &mut tickets,
                Ask::Preview(PreviewSchedule {
                    cadence: cadence.clone(),
                    after: Some(after),
                    count: PreviewCount::try_from(1).unwrap(),
                }),
            )
            .unwrap();
        assert!(form.accept(
            &preview,
            Ok(Value::Preview(Box::new(SchedulePreview {
                cadence: cadence.clone(),
                after,
                runs: vec![run],
            })))
        ));
        let local = wall_clock.parse::<NaiveDateTime>().unwrap();
        let expected = catalog
            .schedules()
            .form_preview_line(
                &Date::DateTime {
                    date: local.date(),
                    time: local.time(),
                    zone: displayed_zone.to_owned(),
                },
                &locale::cadence(&cadence, catalog).unwrap(),
            )
            .unwrap();
        assert_eq!(
            super::preview_label(&form, catalog).unwrap().as_ref(),
            expected.as_str()
        );
    }
}

fn forecast_form(tickets: &mut Tickets) -> Form {
    let connection = ConnectionEpochs::default()
        .admit(MachineKey::from_book("laptop"), NodeId::random())
        .unwrap();
    let mut form = Form::new(connection, Draft::create(None), false);
    let targets = form.issue(tickets, Ask::Targets).unwrap();
    assert!(form.accept(
        &targets,
        Ok(Value::Targets(Box::new(Targets {
            projects: Vec::new(),
            worktrees: Vec::new(),
            harnesses: Vec::new(),
            agents: Vec::new(),
            scopes: Ok(vec![Scope::Operate]),
            machine_zone: Some("Europe/London".parse().unwrap()),
            device_zone: Some("Asia/Seoul".parse().unwrap()),
        })))
    ));
    form.draft.cadence.select(Choice::Daily);
    form
}
