//! The rows' shortcut numbers (TRACKER 663, Paseo's shortcut badge): while
//! the jump modifier is held, the first nine rows in the order the keys
//! walk are numbered from 1; otherwise none is.
use gpui::TestAppContext;
use vessel_app_view::attention::Bucket;
use vessel_app_view::prefs::Grouping;
use vessel_app_view::{Card, Fleet, Machine, Reach};
use vessel_proto::inbox_attention::AgentStateBucket;
use vessel_proto::{HarnessKind, SessionId, SessionInfo, SessionMode, SessionSpec, SessionStatus};

use super::Numbers;
use crate::shell::{Shell, language_tests};

fn machine(name: &str, count: u16) -> Machine {
    let sessions = (0..count)
        .map(|index| {
            // Newer first: the sidebar lists the last created at the top.
            let at = chrono::DateTime::from_timestamp(i64::from(index), 0).unwrap();
            let id: SessionId = format!("{index:08x}-0000-4000-8000-0000000000{name}")
                .parse()
                .unwrap();
            let spec = SessionSpec::new(
                HarnessKind::ClaudeCode,
                SessionMode::Structured {
                    model: None,
                    resume: None,
                    options: Vec::new(),
                },
            );
            let mut info = SessionInfo::new(id, spec, at);
            info.status = SessionStatus::Running;
            Card::from_session(name, &info)
        })
        .collect();
    Machine {
        connection_epoch: None,
        node: None,
        name: name.to_owned(),
        reach: Reach::Online,
        sessions,
        agents: Vec::new(),
        protocol: Some(vessel_proto::PROTOCOL_VERSION),
        version: None,
    }
}

#[gpui::test]
fn the_first_nine_rows_the_keys_walk_are_numbered_while_held(cx: &mut TestAppContext) {
    language_tests::init(cx);
    let (shell, cx) = cx.add_window_view(Shell::without_io);
    shell.update(cx, |shell, _| {
        shell.fleet = Fleet {
            machines: vec![machine("aa", 4), machine("bb", 8)],
            read_at: None,
        };
        shell.prefs.settings.sidebar.group = Grouping::Machine;
    });
    shell.read_with(cx, |shell, _| {
        let order: Vec<Card> = shell
            .fleet
            .sidebar_order(shell.prefs.settings.sidebar)
            .into_iter()
            .cloned()
            .collect();
        // Four of the first machine, five of the second (its first five).
        assert_eq!(order.len(), 9);
        let held = Numbers::of_shell(shell, true);
        for (index, card) in order.iter().enumerate() {
            assert_eq!(held.of(card), index.checked_add(1));
        }
        let released = Numbers::of_shell(shell, false);
        assert!(order.iter().all(|card| released.of(card).is_none()));
        // A row past the ninth has no number.
        let beyond = shell
            .fleet
            .machines
            .iter()
            .flat_map(|machine| &machine.sessions)
            .find(|card| !order.iter().any(|listed| listed.session == card.session));
        assert_eq!(beyond.and_then(|card| held.of(card)), None);
    });
}

#[gpui::test]
fn status_groups_and_shortcuts_move_the_exact_host_row_after_attention_changes(
    cx: &mut TestAppContext,
) {
    language_tests::init(cx);
    let (shell, cx) = cx.add_window_view(Shell::without_io);
    shell.update(cx, |shell, _| {
        let mut first = machine("aa", 5);
        let mut second = machine("bb", 1);
        for (card, bucket) in first.sessions.iter_mut().zip(AgentStateBucket::ALL) {
            card.detail.state_bucket = Some(bucket);
        }
        // A node can carry the same ID as another node. Group and shortcut
        // selection must continue to use each row's original host.
        second.sessions[0].session = first.sessions[2].session;
        second.sessions[0].detail.state_bucket = Some(AgentStateBucket::Failed);
        shell.fleet = Fleet {
            machines: vec![first, second],
            read_at: None,
        };
        shell.prefs.settings.sidebar.group = Grouping::Status;
    });
    let assert_order = |shell: &Shell, expected: &[Bucket]| {
        let view = shell.prefs.settings.sidebar;
        let groups = shell.fleet.sidebar_statuses(view, 10);
        let buckets: Vec<_> = groups.iter().map(|group| group.bucket).collect();
        assert_eq!(buckets.as_slice(), expected);
        let numbers = Numbers::of_shell(shell, true);
        for (index, card) in groups.iter().flat_map(|group| &group.sessions).enumerate() {
            assert_eq!(numbers.of(card), index.checked_add(1));
        }
        assert_eq!(numbers.of(&shell.fleet.machines[1].sessions[0]), Some(3));
    };
    shell.read_with(cx, |shell, _| {
        assert_order(
            shell,
            &[
                Bucket::NeedsInput,
                Bucket::Failed,
                Bucket::Review,
                Bucket::Working,
                Bucket::Done,
            ],
        );
        assert_eq!(
            Numbers::of_shell(shell, true).of(&shell.fleet.machines[0].sessions[2]),
            Some(5)
        );
    });
    shell.update(cx, |shell, _| {
        shell.fleet.machines[0].sessions[2].detail.state_bucket = Some(AgentStateBucket::Review);
    });
    shell.read_with(cx, |shell, _| {
        assert_order(
            shell,
            &[
                Bucket::NeedsInput,
                Bucket::Failed,
                Bucket::Review,
                Bucket::Done,
            ],
        );
        assert_eq!(shell.fleet.machines[1].sessions[0].bucket(), Bucket::Failed);
    });
}
