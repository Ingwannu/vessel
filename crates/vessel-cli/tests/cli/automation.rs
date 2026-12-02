//! `vessel schedule` and `vessel prompt` (protocol 11, ADR 0033) against a
//! node in this process with `fake-acp` as Claude's adapter: a schedule
//! made, listed, run now, changed, paused and deleted, named by its name;
//! a time zone the node does not know refused; a saved prompt saved,
//! replaced under its name, shown, sent into a session's queue and
//! deleted. The scheduler's timing is tested on a clock the node's tests
//! move; nothing here waits for a due time.

use crate::support::{Fixture, Ran, within};

mod schedule_logs;

fn ok(ran: &Ran) -> &str {
    assert!(ran.ok, "stdout: {}\nstderr: {}", ran.stdout, ran.stderr);
    &ran.stdout
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_schedule_is_made_run_changed_and_removed_by_its_name() {
    within(async {
        let fixture = Fixture::start().await;
        let made = fixture
            .vessel(
                &[
                    "schedule",
                    "create",
                    "--name",
                    "nightly",
                    "--every",
                    "1h",
                    "--harness",
                    "claude",
                    "--prompt",
                    "plain",
                ],
                b"",
            )
            .await;
        let line = ok(&made);
        assert!(
            line.contains("nightly") && line.contains("every 3600s"),
            "{line}"
        );

        let listed = fixture.vessel(&["schedule", "list"], b"").await;
        assert_eq!(ok(&listed).lines().count(), 1, "{}", listed.stdout);

        let run = fixture.vessel(&["schedule", "run", "nightly"], b"").await;
        let run = ok(&run);
        assert!(run.starts_with("#1 ") && run.contains("started"), "{run}");
        let runs = fixture.vessel(&["schedule", "runs", "nightly"], b"").await;
        assert!(ok(&runs).contains("asked by Owner"), "{}", runs.stdout);

        let edited = fixture
            .vessel(&["schedule", "edit", "nightly", "--every", "2h"], b"")
            .await;
        assert!(ok(&edited).contains("every 7200s"), "{}", edited.stdout);
        let shown = fixture.vessel(&["schedule", "show", "nightly"], b"").await;
        let shown = ok(&shown);
        assert!(
            shown.contains("a new claude") && shown.contains("prompt:\nplain"),
            "{shown}"
        );
        // `--keep` alone changes what follows a run, the rest of the
        // session's spec as it was.
        let kept = fixture
            .vessel(&["schedule", "edit", "nightly", "--keep"], b"")
            .await;
        let _line = ok(&kept);
        let shown = fixture.vessel(&["schedule", "show", "nightly"], b"").await;
        let shown = ok(&shown);
        assert!(shown.contains("session each run (kept)"), "{shown}");

        let paused = fixture.vessel(&["schedule", "pause", "nightly"], b"").await;
        assert!(ok(&paused).contains("paused since"), "{}", paused.stdout);
        let deleted = fixture
            .vessel(&["schedule", "delete", "nightly"], b"")
            .await;
        assert!(ok(&deleted).starts_with("deleted "), "{}", deleted.stdout);
        let gone = fixture.vessel(&["schedule", "show", "nightly"], b"").await;
        assert!(!gone.ok && gone.stderr.contains("no schedule matches"));

        // The node judges the zone.
        let mars = fixture
            .vessel(
                &[
                    "schedule",
                    "create",
                    "--cron",
                    "0 9 * * *",
                    "--tz",
                    "Mars/Olympus",
                    "--harness",
                    "claude",
                    "--prompt",
                    "plain",
                ],
                b"",
            )
            .await;
        assert!(
            !mars.ok && mars.stderr.contains("time zone"),
            "{}",
            mars.stderr
        );
    })
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_schedule_edit_clears_only_requested_run_limits() {
    within(async {
        let fixture = Fixture::start().await;
        let expiry = "2099-12-31T00:00:00Z";
        let made = fixture
            .vessel(
                &[
                    "schedule",
                    "create",
                    "--name",
                    "limited",
                    "--every",
                    "1h",
                    "--harness",
                    "claude",
                    "--prompt",
                    "fixture",
                    "--paused",
                    "--max-runs",
                    "4",
                    "--ends-at",
                    expiry,
                ],
                b"",
            )
            .await;
        assert!(ok(&made).contains("paused since"));

        for (clear, set, value) in [
            ("--no-max-runs", "--max-runs", "2"),
            ("--no-ends-at", "--ends-at", expiry),
        ] {
            let conflicting = fixture
                .vessel(&["schedule", "edit", "limited", clear, set, value], b"")
                .await;
            assert!(!conflicting.ok && conflicting.stderr.contains("cannot be used with"));
        }
        let shown = fixture.vessel(&["schedule", "show", "limited"], b"").await;
        let initial = ok(&shown);
        assert!(initial.contains("at most 4 runs"));
        assert!(initial.contains("ends at 2099-12-31"));
        let target = initial.lines().find(|line| line.starts_with("target: "));
        assert_eq!(
            target,
            Some("target: a new claude-code session each run (archived after its first turn)"),
            "{initial}"
        );

        let edited = fixture
            .vessel(&["schedule", "edit", "limited", "--no-max-runs"], b"")
            .await;
        assert!(ok(&edited).contains("paused since"));
        let shown = fixture.vessel(&["schedule", "show", "limited"], b"").await;
        let text = ok(&shown);
        assert!(!text.contains("at most"));
        assert!(text.contains("ends at 2099-12-31"));
        assert_eq!(
            text.lines().find(|line| line.starts_with("target: ")),
            target,
            "{text}"
        );

        let edited = fixture
            .vessel(
                &[
                    "schedule",
                    "edit",
                    "limited",
                    "--max-runs",
                    "3",
                    "--no-ends-at",
                ],
                b"",
            )
            .await;
        assert!(ok(&edited).contains("paused since"));
        let shown = fixture.vessel(&["schedule", "show", "limited"], b"").await;
        let text = ok(&shown);
        assert!(text.contains("at most 3 runs"));
        assert!(!text.contains("ends at"));
        assert_eq!(
            text.lines().find(|line| line.starts_with("target: ")),
            target,
            "{text}"
        );
        assert!(text.contains("every 3600s"));
        assert!(text.contains("prompt:\nfixture"));
    })
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_saved_prompt_is_saved_replaced_sent_and_removed() {
    within(async {
        let fixture = Fixture::start().await;
        let saved = fixture
            .vessel(&["prompt", "save", "review", "--text", "plain"], b"")
            .await;
        let first = ok(&saved).to_owned();
        assert!(
            first.contains("review") && first.contains("machine"),
            "{first}"
        );
        // Saving under the same name changes that prompt.
        let again = fixture
            .vessel(&["prompt", "save", "review", "--text", "describe"], b"")
            .await;
        assert_eq!(
            ok(&again).split_whitespace().next(),
            first.split_whitespace().next(),
            "the same prompt"
        );
        let listed = fixture.vessel(&["prompt", "list"], b"").await;
        assert_eq!(ok(&listed).lines().count(), 1);
        let shown = fixture.vessel(&["prompt", "show", "review"], b"").await;
        assert_eq!(ok(&shown), "describe\n");

        let cwd = fixture.cwd();
        let run = fixture
            .vessel(
                &["run", "claude", "--structured", "--detach", "--cwd", &cwd],
                b"",
            )
            .await;
        let session = ok(&run).trim().to_owned();
        let sent = fixture
            .vessel(&["prompt", "run", "review", "--session", &session], b"")
            .await;
        assert!(ok(&sent).starts_with(&session), "{}", sent.stdout);
        // A prompt that says nothing about a session to start cannot.
        let new = fixture
            .vessel(&["prompt", "run", "review", "--new"], b"")
            .await;
        assert!(
            !new.ok && new.stderr.contains("--session"),
            "{}",
            new.stderr
        );

        let deleted = fixture.vessel(&["prompt", "delete", "review"], b"").await;
        assert!(ok(&deleted).starts_with("deleted "));
        let none = fixture.vessel(&["prompt", "list"], b"").await;
        assert!(ok(&none).is_empty());
    })
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_schedule_selects_and_snapshots_saved_prompt_text() {
    within(async {
        let fixture = Fixture::start().await;
        let saved = fixture
            .vessel(&["prompt", "save", "review", "--text", "first text"], b"")
            .await;
        let prompt_id = ok(&saved).split_whitespace().next().unwrap();
        let made = fixture
            .vessel(
                &[
                    "schedule",
                    "create",
                    "--name",
                    "nightly",
                    "--every",
                    "1h",
                    "--harness",
                    "claude",
                    "--paused",
                    "--saved-prompt",
                    "review",
                ],
                b"",
            )
            .await;
        assert!(ok(&made).contains("paused"));
        let changed = fixture
            .vessel(&["prompt", "save", "review", "--text", "second text"], b"")
            .await;
        assert_eq!(ok(&changed).split_whitespace().next(), Some(prompt_id));
        let shown = fixture.vessel(&["schedule", "show", "nightly"], b"").await;
        let initial = ok(&shown);
        assert!(initial.contains("prompt:\nfirst text\n"));
        let target = initial.lines().find(|line| line.starts_with("target: "));
        assert_eq!(
            target,
            Some("target: a new claude-code session each run (archived after its first turn)"),
            "{initial}"
        );

        let conflict = fixture
            .vessel(
                &[
                    "schedule",
                    "edit",
                    "nightly",
                    "--saved-prompt",
                    prompt_id,
                    "--prompt",
                    "wrong",
                ],
                b"",
            )
            .await;
        assert!(!conflict.ok && conflict.stderr.contains("cannot be used with"));
        let edited = fixture
            .vessel(
                &["schedule", "edit", "nightly", "--saved-prompt", prompt_id],
                b"",
            )
            .await;
        assert!(ok(&edited).contains("paused"));
        let deleted = fixture.vessel(&["prompt", "delete", "review"], b"").await;
        assert!(ok(&deleted).starts_with("deleted "));
        let missing = fixture
            .vessel(
                &["schedule", "edit", "nightly", "--saved-prompt", "review"],
                b"",
            )
            .await;
        assert!(!missing.ok && missing.stderr.contains("no saved prompt matches"));

        let shown = fixture.vessel(&["schedule", "show", "nightly"], b"").await;
        let text = ok(&shown);
        assert!(text.contains("prompt:\nsecond text\n"));
        assert_eq!(
            text.lines().find(|line| line.starts_with("target: ")),
            target,
            "{text}"
        );
    })
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn schedule_preview_uses_node_calculation_without_saving() {
    within(async {
        let fixture = Fixture::start().await;
        let preview = fixture
            .vessel(
                &[
                    "schedule",
                    "preview",
                    "--cron",
                    "15 9 * * 1-5",
                    "--tz",
                    "UTC",
                    "--after",
                    "2026-01-05T09:14:30Z",
                    "--count",
                    "2",
                ],
                b"",
            )
            .await;
        assert!(preview.ok, "{}", preview.stderr);
        assert_eq!(
            preview.stdout,
            "2026-01-05T09:15:00+00:00\n2026-01-06T09:15:00+00:00\n"
        );
        let empty = fixture.vessel(&["schedule", "list"], b"").await;
        assert!(empty.ok, "{}", empty.stderr);
        assert_eq!(empty.stdout, "");
        let invalid = fixture
            .vessel(
                &["schedule", "preview", "--every", "1h", "--count", "11"],
                b"",
            )
            .await;
        assert!(!invalid.ok);
        fixture.stop().await;
    })
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn heartbeat_cadence_command_preserves_the_target_and_prompt() {
    within(async {
        let fixture = Fixture::start().await;
        let cwd = fixture.cwd();
        let started = fixture
            .vessel(
                &["run", "claude", "--structured", "--detach", "--cwd", &cwd],
                b"",
            )
            .await;
        let session = ok(&started).trim();
        let heartbeat = fixture
            .vessel(
                &[
                    "schedule",
                    "create",
                    "--name",
                    "heartbeat",
                    "--session",
                    session,
                    "--every",
                    "1h",
                    "--prompt",
                    "fixture prompt",
                ],
                b"",
            )
            .await;
        assert!(ok(&heartbeat).contains("every 3600s"));
        let changed = fixture
            .vessel(&["schedule", "cadence", "heartbeat", "--every", "2h"], b"")
            .await;
        assert!(ok(&changed).contains("every 7200s"));
        let shown = fixture
            .vessel(&["schedule", "show", "heartbeat"], b"")
            .await;
        assert!(ok(&shown).contains(&format!("session {session}")));
        assert!(ok(&shown).contains("prompt:\nfixture prompt"));

        let ordinary = fixture
            .vessel(
                &[
                    "schedule",
                    "create",
                    "--name",
                    "ordinary",
                    "--harness",
                    "claude",
                    "--every",
                    "1h",
                    "--prompt",
                    "fixture prompt",
                ],
                b"",
            )
            .await;
        let _shown = ok(&ordinary);
        let refused = fixture
            .vessel(&["schedule", "cadence", "ordinary", "--every", "2h"], b"")
            .await;
        assert!(!refused.ok && refused.stderr.contains("existing-session target"));
    })
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_schedule_edit_clears_only_an_explicitly_blank_name() {
    within(async {
        let fixture = Fixture::start().await;
        let created = fixture
            .vessel(
                &[
                    "schedule",
                    "create",
                    "--name",
                    "nightly",
                    "--cron",
                    "0 9 * * *",
                    "--tz",
                    "UTC",
                    "--harness",
                    "claude",
                    "--prompt",
                    "original prompt",
                    "--keep",
                    "--paused",
                    "--max-runs",
                    "3",
                    "--ends-at",
                    "2099-12-31T00:00:00Z",
                ],
                b"",
            )
            .await;
        assert!(ok(&created).contains("nightly"));
        let client = fixture.owner().await;
        let original = client.schedules().await.unwrap().remove(0);
        let id = original.id.to_string();
        let mut expected = original.definition;

        let omitted = fixture
            .vessel(
                &["schedule", "edit", "nightly", "--prompt", "fallback title"],
                b"",
            )
            .await;
        assert!(ok(&omitted).contains("nightly"));
        let renamed_prompt = client.schedule(original.id).await.unwrap();
        expected.prompt = "fallback title".parse().unwrap();
        assert_eq!(renamed_prompt.definition, expected);
        assert_eq!(renamed_prompt.revision, original.revision.wrapping_add(1));

        let cleared = fixture
            .vessel(&["schedule", "edit", "nightly", "--name", ""], b"")
            .await;
        assert_eq!(ok(&cleared).split("  ").nth(1), Some("-"));
        let cleared = client.schedule(original.id).await.unwrap();
        expected.name = None;
        assert_eq!(cleared.definition, expected);
        assert_eq!(cleared.revision, renamed_prompt.revision.wrapping_add(1));
        assert_eq!(cleared.state, original.state);
        let missing_old_name = fixture.vessel(&["schedule", "show", "nightly"], b"").await;
        assert!(!missing_old_name.ok);
        assert!(missing_old_name.stderr.contains("no schedule matches"));

        let set = fixture
            .vessel(&["schedule", "edit", &id, "--name", "restored"], b"")
            .await;
        assert!(ok(&set).contains("restored"));
        let restored = client.schedule(original.id).await.unwrap();
        expected.name = Some("restored".parse().unwrap());
        assert_eq!(restored.definition, expected);
        assert_eq!(restored.revision, cleared.revision.wrapping_add(1));

        let blank = fixture
            .vessel(&["schedule", "edit", &id, "--name", "  "], b"")
            .await;
        assert_eq!(ok(&blank).split("  ").nth(1), Some("-"));
        let blank = client.schedule(original.id).await.unwrap();
        expected.name = None;
        assert_eq!(blank.definition, expected);
        assert_eq!(blank.revision, restored.revision.wrapping_add(1));
        fixture.stop().await;
    })
    .await;
}
