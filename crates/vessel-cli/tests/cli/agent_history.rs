//! CLI provider history uses the ranked node call and a synthetic ACP profile.

use crate::support::{Fixture, within};

const PROFILE_TEXT: &str = r#"
[profiles.work]
harness = "claude"
env = { FAKE_ACP_REPLAY_USER = "test profile snapshot" }
"#;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn history_search_matches_the_selected_accounts_provider_history() {
    within(async {
        let fixture = Fixture::start_with(|config, _| {
            std::fs::write(config.data_dir.profiles_path(), PROFILE_TEXT).unwrap();
        })
        .await;
        let directory = fixture.cwd();
        let args = &[
            "history",
            "claude",
            "--cwd",
            &directory,
            "--search",
            "  TEST PROFILE SNAPSHOT  ",
        ];
        let default = fixture.vessel(args, b"").await;
        assert!(default.ok, "{}", default.stderr);
        assert_eq!(default.stdout, "no matching conversations to import\n");
        let scoped = [&args[..], &["--profile", "work", "--limit", "3"]].concat();
        let output = fixture.vessel(&scoped, b"").await;
        assert!(output.ok, "{}", output.stderr);
        assert!(output.stdout.contains("past-1 "), "{}", output.stdout);
        assert!(
            output.stdout.contains("--profile work --resume"),
            "{}",
            output.stdout
        );
        assert!(!output.stdout.contains("more:"));
        assert!(!output.stdout.contains("test profile snapshot"));
        let limited = [&args[..], &["--profile", "work", "--limit", "1"]].concat();
        let output = fixture.vessel(&limited, b"").await;
        assert!(output.ok, "{}", output.stderr);
        assert!(output.stdout.contains("past-3 "), "{}", output.stdout);
        assert!(!output.stdout.contains("past-2 "));
        let conflict = [&args[..], &["--more", "0~"]].concat();
        let refused = fixture.vessel(&conflict, b"").await;
        assert!(!refused.ok);
        assert!(refused.stderr.contains("--more"), "{}", refused.stderr);
        assert!(fixture.owner().await.sessions().await.unwrap().is_empty());
        fixture.stop().await;
    })
    .await;
}
