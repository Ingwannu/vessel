//! Exercise discovery through the shipped CLI and node with offline provider data.
use crate::support::{Fixture, within};
use vessel_harness::LimitProbe;
use vessel_proto::usage_reports::{UsageReportLookup, UsageReports};

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn account_reports_print_independent_windows_and_inspect_the_same_id() {
    within(async {
        let fixture = Fixture::start_with(|config, data| {
            let home = data.join("user-home/.codex");
            std::fs::create_dir_all(&home).unwrap();
            std::fs::write(
                home.join("auth.json"),
                br#"{"tokens":{"access_token":"synthetic-usage-fixture"}}"#,
            )
            .unwrap();
            let body = data.join("usage-report-response.json");
            std::fs::write(
                &body,
                br#"{"rate_limit":{"primary_window":{"used_percent":42},"secondary_window":{"used_percent":83}}}"#,
            )
            .unwrap();
            config.limits = LimitProbe::Recorded {
                root: data.to_owned(),
                body,
                status: 200,
                retry_after: None,
            };
        })
        .await;

        let off = fixture.vessel(&["usage", "ls"], b"").await;
        assert!(off.ok, "{}", off.stderr);
        assert!(off.stdout.contains("lookup is off"));
        let enabled = fixture.vessel(&["usage", "lookup", "on"], b"").await;
        assert!(enabled.ok, "{}", enabled.stderr);
        let listed = fixture
            .vessel(&["usage", "ls", "--refresh", "--json"], b"")
            .await;
        assert!(listed.ok, "{}", listed.stderr);
        let reports: UsageReports = serde_json::from_str(&listed.stdout).unwrap();
        let account = reports
            .reports
            .as_slice()
            .iter()
            .find(|entry| entry.saved_login == Some(vessel_proto::limits::LimitLoginStore::Codex))
            .expect("fixture must include a Codex account");
        let id = account.id().to_string();
        let human = fixture.vessel(&["usage", "ls"], b"").await;
        assert!(human.ok, "{}", human.stderr);
        assert!(human.stdout.contains(&id));
        assert!(human.stdout.contains("42% used."));
        assert!(human.stdout.contains("83% used."));
        assert!(!human.stdout.contains("synthetic-usage-fixture"));

        let inspected = fixture
            .vessel(&["usage", "inspect", &id, "--json"], b"")
            .await;
        assert!(inspected.ok, "{}", inspected.stderr);
        let UsageReportLookup::Found { report, .. } =
            serde_json::from_str(&inspected.stdout).unwrap()
        else {
            panic!("inspection must return the discovered report");
        };
        assert_eq!(report.as_ref(), account);

        let unknown = fixture
            .vessel(&["usage", "inspect", "codex-usage-source:unknown"], b"")
            .await;
        assert!(!unknown.ok);
        assert!(unknown.stderr.contains("unknown account usage report"));
        fixture.stop().await;
    })
    .await;
}
