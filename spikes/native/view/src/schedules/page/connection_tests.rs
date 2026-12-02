//! Portable admission races: canonical context, never alias/node inference.
use super::tests::{context, key, loaded, now, rebound, snapshot};
use super::*;
use crate::connection::{ConnectionEpochs, MachineKey as AdmittedKey};
use crate::schedules::{Action, tests::info};
use vessel_proto::automation::{EndReason, ScheduleTarget};

#[test]
fn absent_or_legacy_admission_never_dispatches_a_read() {
    let mut page = Page::default();
    page.machines(&[key("laptop")]);
    assert!(page.due().is_empty());
    let mut machine = crate::Machine::unreachable("laptop".into(), "synthetic");
    machine.node = Some(context(&key("laptop")).node());
    let fleet = crate::Fleet {
        machines: vec![machine],
        read_at: Some(now()),
    };
    assert!(!page.admissions(&fleet));
    assert_eq!(page.body(), Body::Empty);
    assert!(page.problems().is_empty());
    assert!(page.due().is_empty());
    assert!(!page.admitted(context(&key("other"))));
}
#[test]
fn another_node_reusing_the_alias_clears_old_rows_and_refuses_late_read_and_write() {
    let (mut page, row) = loaded();
    let old_write = page.act(&row, Action::RunNow).unwrap();
    page.refresh();
    let old_read = page.due().remove(0);
    let mut epochs = ConnectionEpochs::default();
    let replacement = epochs
        .admit(
            AdmittedKey::from_book("laptop"),
            "00000000-0000-4000-8000-000000000002".parse().unwrap(),
        )
        .unwrap();
    assert!(page.admitted(replacement.clone()));
    assert!(page.visible_rows().is_empty());
    assert!(page.row(&row).is_none());
    assert!(!page.accept_list(&old_read, Ok(snapshot(vec![info()]))));
    page.written(&old_write, Ok(WriteValue::Deleted));
    assert!(page.visible_rows().is_empty());
    let current = page.due().remove(0);
    assert_eq!(current.connection(), &replacement);
    assert!(current.ticket > old_read.ticket);
    let mut new_info = info();
    new_info.definition.name = Some("Replacement machine data".parse().unwrap());
    assert!(page.accept_list(&current, Ok(snapshot(vec![new_info.clone()]))));
    assert_eq!(page.row(&row).unwrap().schedule, &new_info);
    page.written(&old_write, Ok(WriteValue::Deleted));
    assert_eq!(page.row(&row).unwrap().schedule, &new_info);
}
#[test]
fn same_node_new_epoch_keeps_cached_facts_but_blocks_actions_until_admitted() {
    let (mut page, row) = loaded();
    let old = page.act(&row, Action::RunNow).unwrap();
    page.connected(&row.machine);
    assert!(page.visible_rows().is_empty());
    assert!(page.problems().is_empty());
    assert!(page.row(&row).is_some());
    assert!(page.row(&row).unwrap().menu_entries().is_empty());
    assert!(page.due().is_empty());
    let fresh = rebound(&row.machine);
    assert_eq!(fresh.node(), old.connection().node());
    assert_ne!(fresh.epoch(), old.connection().epoch());
    assert!(page.admitted(fresh.clone()));
    assert!(page.act(&row, Action::RunNow).is_none());
    let read = page.due().remove(0);
    assert_eq!(read.connection(), &fresh);
    page.listed(&read, Ok(snapshot(vec![info()])));
    page.written(&old, Ok(WriteValue::Deleted));
    assert!(page.row(&row).is_some());
    assert_eq!(
        page.row(&row).unwrap().mutation.failure(),
        Some(&Failure::Unconfirmed)
    );
}

#[test]
fn a_heartbeat_uses_only_its_live_admitted_directory_and_expiry_wins() {
    use crate::schedules::{Bucket, Status};
    use vessel_proto::{HarnessKind, SessionInfo, SessionMode, SessionSpec};

    let key = key("laptop");
    let original = context(&key);
    let mut page = Page::default();
    page.machines(&[key.clone(), MachineKey::of("alternate").unwrap()]);
    assert!(page.admitted(original.clone()));
    let target = SessionId::random();
    let mut heartbeat = info();
    let expiry = now()
        .checked_add_signed(chrono::TimeDelta::minutes(1))
        .unwrap();
    heartbeat.definition.ends_at = Some(expiry);
    heartbeat.definition.target = ScheduleTarget::Session { session: target };
    let row = RowKey {
        machine: key.clone(),
        schedule: heartbeat.id,
    };
    let read = page.due().remove(0);
    page.listed(&read, Ok(snapshot(vec![heartbeat])));
    page.set_clock(now());
    assert_eq!(page.row(&row).unwrap().status(), Status::Active);

    let mut owner = crate::Machine::unreachable("laptop".into(), "directory pending");
    owner.node = Some(original.node());
    owner.connection_epoch = Some(original.epoch());
    let mut alternate = owner.clone();
    alternate.name = "alternate".into();
    alternate.reach = crate::Reach::Online;
    let session = SessionInfo::new(
        target,
        SessionSpec::new(
            HarnessKind::ClaudeCode,
            SessionMode::Structured {
                model: None,
                resume: None,
                options: Vec::new(),
            },
        ),
        now(),
    );
    let card = crate::Card::from_session("alternate", &session);
    alternate.sessions.push(card);
    let mut fleet = crate::Fleet {
        machines: vec![owner, alternate],
        read_at: Some(now()),
    };
    assert!(page.admissions(&fleet));
    assert_eq!(page.row(&row).unwrap().status(), Status::Active);

    fleet.machines.first_mut().unwrap().reach = crate::Reach::Online;
    assert!(page.admissions(&fleet));
    assert!(page.visible_rows().is_empty());
    page.bucket = Bucket::Ended;
    assert_eq!(
        page.visible_rows().first().unwrap().status(),
        Status::Ended(EndReason::TargetGone)
    );
    let actions: Vec<_> = page
        .row(&row)
        .unwrap()
        .menu_entries()
        .into_iter()
        .map(|entry| entry.action)
        .collect();
    assert_eq!(actions, [Action::Delete]);

    fleet
        .machines
        .first_mut()
        .unwrap()
        .sessions
        .push(crate::Card::from_session("laptop", &session));
    assert!(page.admissions(&fleet));
    assert_eq!(page.row(&row).unwrap().status(), Status::Active);
    fleet.machines.first_mut().unwrap().sessions.clear();
    assert!(page.admissions(&fleet));
    page.set_clock(expiry);
    assert_eq!(
        page.visible_rows().first().unwrap().status(),
        Status::Ended(EndReason::Expired)
    );
}
#[test]
fn a_forged_context_echo_cannot_release_the_expected_tickets_capacity() {
    let mut page = Page::default();
    tests::bound(&mut page, &[key("laptop")]);
    let original = page.due().remove(0);
    let wrong = Request::on(rebound(&key("laptop")), original.ticket, original.ask);
    assert!(!page.accept_list(&wrong, Ok(snapshot(vec![info()]))));
    assert_eq!(page.pending(), 1);
    assert!(page.visible_rows().is_empty());
    assert!(page.accept_list(&original, Ok(snapshot(vec![info()]))));
    assert_eq!(page.pending(), 0);
}
