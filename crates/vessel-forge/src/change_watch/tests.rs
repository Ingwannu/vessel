//! Deterministic subscription checks using the existing in-memory Forge.

use std::sync::Arc;

use vessel_proto::forge::{PullBody, PullNumber, RepoRef};
use vessel_proto::workspace::BranchName;

use super::*;
use crate::fake::{Failure, FakeForge, pull};
use crate::{ForgeError, Read, Timeline};

const START: DateTime<Utc> = DateTime::UNIX_EPOCH;
const FIRST_HEAD: &str = "0123456789abcdef0123456789abcdef01234567";
const NEXT_HEAD: &str = "1234567890abcdef1234567890abcdef12345678";

struct Fixture {
    forge: Arc<FakeForge>,
    branch: BranchName,
    read: Read,
    target: WatchTarget,
}

impl Fixture {
    fn new() -> Self {
        let repo = repo();
        let branch = "topic".parse().unwrap();
        let mut read = pull(
            &repo,
            PullNumber::new(7).unwrap(),
            &branch,
            &FIRST_HEAD.parse().unwrap(),
        )
        .unwrap();
        read.pull.checks.state = ChecksState::None;
        let target = WatchTarget::resolve(&repo, &read.pull.summary.url).unwrap();
        let forge = FakeForge::new();
        forge.put(branch.clone(), read.clone());
        Self {
            forge,
            branch,
            read,
            target,
        }
    }

    fn checks(&mut self, head: &str, state: ChecksState, runs: Vec<CheckRun>) {
        self.read.pull.summary.head_commit = head.parse().unwrap();
        self.read.pull.summary.checks = state;
        self.read.pull.checks.state = state;
        self.read.pull.checks.failed = u32::from(state == ChecksState::Failing);
        self.read.pull.checks.passed = u32::from(state == ChecksState::Passing);
        self.read.pull.checks.runs = runs;
        self.save();
    }

    fn save(&self) {
        self.forge.put(self.branch.clone(), self.read.clone());
    }

    fn timeline(&self, items: Vec<TimelineItem>, truncated: bool) {
        self.forge.put_timeline(
            repo(),
            self.read.pull.summary.number,
            Timeline { items, truncated },
        );
    }

    async fn snapshot(&self) -> WatchSnapshot {
        self.target.snapshot(self.forge.as_ref()).await.unwrap()
    }
}

fn repo() -> RepoRef {
    RepoRef {
        kind: vessel_proto::forge::ForgeKind::Github,
        host: "github.com".parse().unwrap(),
        path: "owner/name".parse().unwrap(),
    }
}

fn generation(raw: u64) -> ChangeWatchId {
    format!("00000000-0000-4000-8000-{raw:012x}")
        .parse()
        .unwrap()
}

fn comment(id: &str) -> TimelineItem {
    TimelineItem::Comment {
        id: id.parse().unwrap(),
        author: None,
        body: PullBody::lossy("untrusted review text"),
        created_at: START,
        url: None,
        review: None,
        thread: None,
    }
}

fn review(id: &str, state: ReviewState) -> TimelineItem {
    TimelineItem::Review {
        id: id.parse().unwrap(),
        author: None,
        body: PullBody::lossy("untrusted review text"),
        created_at: START,
        url: None,
        state,
    }
}

#[test]
fn watch_url_is_derived_from_the_authorized_origin_and_repository() {
    let repo = repo();
    let resolve = |input: &str| WatchTarget::resolve(&repo, &input.parse().unwrap());
    let target = resolve("https://GITHUB.com/OWNER/Name/pull/07/#review-1").unwrap();
    assert_eq!(
        target.url().as_str(),
        "https://github.com/owner/name/pull/7"
    );
    for input in [
        "https://github.com.example/owner/name/pull/7",
        "https://github.com:8443/owner/name/pull/7",
        "https://github.com/other/name/pull/7",
        "https://github.com/owner/name/../name/pull/7",
        "https://github.com/owner/name/pull/2147483648",
    ] {
        assert!(resolve(input).is_none(), "accepted {input}");
    }
}

#[tokio::test]
async fn watch_seeds_the_initial_read_and_delivers_new_facts_after_the_turn() {
    let mut fixture = Fixture::new();
    fixture.timeline(vec![comment("IC_1")], false);
    let initial = fixture.snapshot().await;
    assert_eq!(initial.pull().summary.head_commit.as_str(), FIRST_HEAD);
    let id = generation(1);
    let now = Instant::now();
    let ready = now.checked_add(DIGEST_WINDOW).unwrap();
    let mut watch = ChangeWatch::start(id, &initial, START).unwrap();
    assert!(
        !watch.deliver_ready(ready, true, |_, _| true),
        "no historical digest"
    );

    let check = CheckRun::named("build".parse().unwrap(), CheckState::Failed, None);
    fixture.checks(FIRST_HEAD, ChecksState::Failing, vec![check]);
    fixture.timeline(
        vec![
            comment("IC_1"),
            comment("IC_2"),
            review("PRR_1", ReviewState::ChangesRequested),
            review("PRR_2", ReviewState::Approved),
        ],
        false,
    );
    let changed = fixture.snapshot().await;
    assert_eq!(watch.observe(id, &changed, now), WatchUpdate::Applied);
    assert_eq!(watch.observe(id, &changed, now), WatchUpdate::Applied);
    let passed = CheckRun::named("build".parse().unwrap(), CheckState::Passed, None);
    fixture.checks(NEXT_HEAD, ChecksState::Passing, vec![passed]);
    assert_eq!(
        watch.observe(id, &fixture.snapshot().await, now),
        WatchUpdate::Applied
    );
    assert!(!watch.deliver_ready(now, true, |_, _| true));
    assert!(!watch.deliver_ready(ready, false, |_, _| true));
    assert!(
        !watch.deliver_ready(ready, true, |_, _| false),
        "actor declined admission"
    );
    assert!(watch.deliver_ready(ready, true, |events, omitted| {
        assert!(!omitted);
        assert_eq!(
            events,
            [
                ChangeEvent::CheckFailed {
                    head: FIRST_HEAD.parse().unwrap(),
                    name: "build".parse().unwrap()
                },
                ChangeEvent::Comment("IC_2".parse().unwrap()),
                ChangeEvent::Review("PRR_1".parse().unwrap(), ReviewState::ChangesRequested),
                ChangeEvent::Review("PRR_2".parse().unwrap(), ReviewState::Approved),
                ChangeEvent::ChecksPassed(NEXT_HEAD.parse().unwrap()),
            ]
        );
        true
    }));
    assert_eq!(
        watch.monitor().map(|monitor| monitor.started_at),
        Some(START)
    );
    assert!(!watch.deliver_ready(ready, true, |_, _| true));
}

#[tokio::test]
async fn monitor_stop_retracts_held_work_and_refuses_an_old_generation() {
    let fixture = Fixture::new();
    let initial = fixture.snapshot().await;
    let first = generation(1);
    let second = generation(2);
    let now = Instant::now();
    let ready = now.checked_add(DIGEST_WINDOW).unwrap();
    let mut watch = ChangeWatch::start(first, &initial, START).unwrap();
    fixture.timeline(vec![comment("IC_2")], false);
    let later = fixture.snapshot().await;
    assert_eq!(watch.observe(first, &later, now), WatchUpdate::Applied);
    assert!(watch.stop(first));
    assert!(watch.monitor().is_none());
    assert!(!watch.deliver_ready(ready, true, |_, _| true));

    let mut replacement = ChangeWatch::start(second, &later, START).unwrap();
    assert!(!replacement.stop(first));
    assert_eq!(replacement.observe(first, &later, now), WatchUpdate::Stale);
    assert_eq!(
        replacement.monitor().map(|monitor| monitor.generation),
        Some(second)
    );
    assert!(replacement.stop(second));
}

#[tokio::test]
async fn closed_watch_ends_its_monitor_and_keeps_the_final_digest() {
    let mut fixture = Fixture::new();
    let id = generation(1);
    let mut watch = ChangeWatch::start(id, &fixture.snapshot().await, START).unwrap();
    let now = Instant::now();
    let ready = now.checked_add(DIGEST_WINDOW).unwrap();
    fixture.read.pull.summary.state = PullState::Merged;
    fixture.save();
    let terminal = fixture.snapshot().await;
    assert_eq!(fixture.forge.calls("timeline"), 1);
    assert!(ChangeWatch::start(id, &terminal, START).is_none());
    assert_eq!(watch.observe(id, &terminal, now), WatchUpdate::Applied);
    assert!(watch.monitor().is_none());
    assert_eq!(watch.observe(id, &terminal, now), WatchUpdate::Stale);
    assert!(!watch.deliver_ready(ready, false, |_, _| true));
    assert!(watch.deliver_ready(ready, true, |events, omitted| {
        assert_eq!(events, [ChangeEvent::Merged]);
        assert!(!omitted);
        true
    }));
}

#[tokio::test]
async fn incomplete_or_unauthorized_observations_do_not_advance_the_watch() {
    let mut fixture = Fixture::new();
    let id = generation(1);
    let mut watch = ChangeWatch::start(id, &fixture.snapshot().await, START).unwrap();
    let now = Instant::now();
    fixture.timeline(vec![comment("IC_2")], true);
    let partial = fixture.snapshot().await;
    assert!(ChangeWatch::start(id, &partial, START).is_none());
    assert_eq!(watch.observe(id, &partial, now), WatchUpdate::Incomplete);

    fixture.read.pull.summary.url = "https://github.com/other/name/pull/7".parse().unwrap();
    fixture.save();
    assert!(matches!(
        fixture.target.snapshot(fixture.forge.as_ref()).await,
        Err(ForgeError::Unexpected { .. })
    ));
    fixture.forge.fail(Some(Failure::NoAccess));
    assert!(matches!(
        fixture.target.snapshot(fixture.forge.as_ref()).await,
        Err(ForgeError::Refused { .. })
    ));
    assert!(!watch.deliver_ready(now.checked_add(DIGEST_WINDOW).unwrap(), true, |_, _| true));
    assert!(watch.monitor().is_some());
}

#[tokio::test]
async fn a_restored_watch_keeps_seen_activity_and_the_original_stop_id() {
    let fixture = Fixture::new();
    fixture.timeline(vec![comment("IC_1")], false);
    let id = generation(1);
    let initial = fixture.snapshot().await;
    let mut watch = ChangeWatch::start(id, &initial, START).unwrap();
    let now = Instant::now();
    fixture.timeline(vec![comment("IC_1"), comment("IC_2")], false);
    let before_restart = fixture.snapshot().await;
    assert_eq!(
        watch.observe(id, &before_restart, now),
        WatchUpdate::Applied
    );
    let bytes = serde_json::to_vec(&watch.checkpoint().unwrap()).unwrap();
    let mut recovered = ChangeWatch::restore(id, serde_json::from_slice(&bytes).unwrap()).unwrap();
    assert_eq!(
        recovered
            .monitor()
            .map(|monitor| (monitor.generation, monitor.started_at)),
        Some((id, START))
    );
    assert_eq!(
        recovered.observe(id, &before_restart, now),
        WatchUpdate::Applied
    );
    let ready = now.checked_add(DIGEST_WINDOW).unwrap();
    assert!(
        recovered.ready_digest(ready).is_none(),
        "seen activity is not replayed"
    );

    fixture.timeline(
        vec![comment("IC_1"), comment("IC_2"), comment("IC_3")],
        false,
    );
    assert_eq!(
        recovered.observe(id, &fixture.snapshot().await, now),
        WatchUpdate::Applied
    );
    assert!(recovered.deliver_ready(ready, true, |events, omitted| {
        !omitted && events == [ChangeEvent::Comment("IC_3".parse().unwrap())]
    }));
}
