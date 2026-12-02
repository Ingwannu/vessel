//! Witnesses for the settings patch boundary.

use serde_json::{Value, json};

use super::{HostSettings, HostSwitch, Provider};

#[test]
fn switch_patches_do_not_send_other_config() {
    assert_eq!(
        HostSwitch::InjectTools.patch(true),
        json!({ "mcp": { "injectIntoAgents": true } })
    );
    assert_eq!(
        HostSwitch::AutoArchiveAfterMerge.patch(false),
        json!({ "autoArchiveAfterMerge": false })
    );
}

#[test]
fn host_authority_takes_precedence_over_a_stale_provider_probe() {
    let config: HostSettings = serde_json::from_value(json!({
        "mcp": { "injectIntoAgents": true },
        "providers": { "custom-agent": { "enabled": false } }
    }))
    .expect("host configuration fixture");
    let provider: Provider = serde_json::from_value(json!({
        "provider": "custom-agent",
        "status": "ready",
        "enabled": true
    }))
    .expect("provider fixture");
    assert!(!config.provider_enabled(&provider));
    assert_eq!(config.enabled(HostSwitch::ResumeOnStartup), None);
}

#[test]
fn profile_rename_retains_opaque_options_and_other_profiles() {
    let initial = json!([
        {
            "id": "p1", "name": "Old", "provider": "custom-agent", "modeId": "review",
            "options": { "futureOption": [1, "second", null] },
            "featureValues": { "oldOption": true },
            "systemPrompt": "Creation only",
            "futurePresentation": { "key": 42 }
        },
        { "id": "p2", "name": "Other", "provider": "codex" }
    ]);
    let config: HostSettings = serde_json::from_value(json!({
        "mcp": { "injectIntoAgents": true },
        "agentProfiles": initial
    }))
    .expect("host configuration fixture");
    let mut edited = config.agent_profiles;
    if let Some(profile) = edited.first_mut() {
        "New".clone_into(&mut profile.name);
    }
    let mut expected = initial;
    if let Some(profile) = expected
        .as_array_mut()
        .and_then(|profiles| profiles.first_mut())
        .and_then(Value::as_object_mut)
    {
        drop(profile.insert("name".to_owned(), json!("New")));
    }
    assert_eq!(
        serde_json::to_value(edited).expect("serialize profiles"),
        expected
    );
}
