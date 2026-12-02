//! The same installation and document IDs on two synthetic hosts.

use std::os::unix::fs::PermissionsExt as _;

use vessel_proto::RawJson;
use vessel_proto::plugins::{
    InstallPlugin, PluginSettingsRead, PluginSettingsWrite, SettingsRevision, WritePluginSettings,
};
use vessel_proto::settings::SetNodeSettings;
use vessel_testkit::{Fake, write_executable};

use crate::support::{Fixture, within};

async fn settings_host() -> Result<Fixture, String> {
    let fixture = Fixture::start().await;
    let folder = fixture.data().join("user-home").join("prefs");
    std::fs::create_dir(&folder)
        .map_err(|error| format!("create the settings plugin directory: {error}"))?;
    let manifest = br#"{"id":"prefs","server":{"command":["./run.sh"]}}"#;
    std::fs::write(folder.join("vessel-plugin.json"), manifest)
        .map_err(|error| format!("write the settings plugin manifest: {error}"))?;
    let executable = Fake::Plugin
        .path()
        .map_err(|error| format!("locate the settings plugin fixture: {error}"))?;
    let launcher = format!("#!/bin/sh\nexec '{}'\n", executable.display());
    let run = folder.join("run.sh");
    write_executable(&run, &launcher)
        .map_err(|error| format!("write the settings plugin launcher: {error}"))?;
    std::fs::set_permissions(run, std::fs::Permissions::from_mode(0o700))
        .map_err(|error| format!("protect the settings plugin launcher: {error}"))?;

    let owner = fixture.owner().await;
    let _settings = owner
        .call(SetNodeSettings {
            plugins_enabled: Some(true),
            ..SetNodeSettings::default()
        })
        .await
        .map_err(|error| format!("enable plugins on the fixture host: {error}"))?;
    let _installed = owner
        .call(InstallPlugin {
            source: "~/prefs".to_owned(),
            id: None,
            reference: None,
        })
        .await
        .map_err(|error| format!("install the settings fixture plugin: {error}"))?;
    Ok(fixture)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn plugin_settings_show_reads_the_document_from_the_selected_host() {
    within(async {
        let first = settings_host()
            .await
            .unwrap_or_else(|error| panic!("first settings host: {error}"));
        let second = settings_host()
            .await
            .unwrap_or_else(|error| panic!("second settings host: {error}"));
        let updated = second
            .owner()
            .await
            .call(WritePluginSettings {
                plugin: "prefs".parse().unwrap(),
                settings: "display".parse().unwrap(),
                revision: SettingsRevision::missing(),
                values: RawJson::from_text(r#"{"color":"green","size":2}"#).unwrap(),
            })
            .await
            .unwrap();
        let PluginSettingsWrite::Saved { revision, values } = updated else {
            panic!("the fixture's settings must save");
        };
        let entry = ["plugin", "settings", "show", "prefs", "display"];
        let original = first.vessel(&entry, b"").await;
        let selected = second
            .vessel(
                &["plugin", "settings", "show", "prefs", "display", "--json"],
                b"",
            )
            .await;
        assert!(original.ok, "{}", original.stderr);
        assert!(selected.ok, "{}", selected.stderr);
        let original: serde_json::Value = serde_json::from_str(&original.stdout).unwrap();
        let selected: PluginSettingsRead = serde_json::from_str(&selected.stdout).unwrap();
        assert_eq!(
            original,
            serde_json::json!({
                "status": "ready",
                "revision": "missing",
                "values": {"color": "blue", "size": 1},
            })
        );
        let PluginSettingsRead::Ready {
            revision: shown,
            values: displayed,
        } = selected
        else {
            panic!("the selected host must return the saved document");
        };
        assert_eq!(shown, revision);
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(displayed.as_text()).unwrap(),
            serde_json::from_str::<serde_json::Value>(values.as_text()).unwrap(),
        );
        first.stop().await;
        second.stop().await;
    })
    .await;
}
