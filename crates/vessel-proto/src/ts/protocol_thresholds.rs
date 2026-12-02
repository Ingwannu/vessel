//! Registers the capability thresholds read by the page.
//! The renderer uses table order so module changes preserve the canonical file.

/// Protocol thresholds the web UI reads, each with what it gates; the
/// declarations end with one constant per entry ([`protocols`]).
pub const PROTOCOLS: &[(&str, Option<crate::ProtocolVersion>, &str)] = &[
    (
        "DIAGNOSTICS_PROTOCOL",
        crate::diagnostics::DIAGNOSTICS_PROTOCOL,
        "`node.diagnostics` (ADR 0074).",
    ),
    (
        "RELOAD_PROTOCOL",
        crate::reload::RELOAD_PROTOCOL,
        "`session.reload` and the `reloaded` record (ADR 0110).",
    ),
    (
        "HOST_FOLDERS_PROTOCOL",
        crate::workspace::host_folders::HOST_FOLDERS_PROTOCOL,
        "`folder.suggest` and `project.icon` (ADR 0112).",
    ),
    (
        "DIAGNOSTICS_WIRE_PROTOCOL",
        crate::diagnostics::DIAGNOSTICS_WIRE_PROTOCOL,
        "`agent.diagnostic`, `node.log` and the report's added sections (ADR 0111).",
    ),
    (
        "PROJECT_DIRECTORY_PROTOCOL",
        crate::registry::PROJECT_DIRECTORY_PROTOCOL,
        "`project.create_directory`, and `~` in project paths (ADR 0113).",
    ),
    (
        "REPOSITORY_SEARCH_PROTOCOL",
        crate::forge::REPOSITORY_SEARCH_PROTOCOL,
        "`forge.repos`: GitHub repository search for Add project (ADR 0088).",
    ),
    (
        "PLUGINS_PROTOCOL",
        crate::plugins::PLUGINS_PROTOCOL,
        "The plugin manager: `plugin.*` and the node's plugin switch (ADR 0115).",
    ),
    (
        "SHARED_TERMINALS_PROTOCOL",
        crate::terminals::SHARED_TERMINALS_PROTOCOL,
        "`terminal.list`'s `changed_from` long poll and a resize's claim or update (ADR 0116).",
    ),
    (
        "DIFF_STAT_PROTOCOL",
        crate::registry::DIFF_STAT_PROTOCOL,
        "The diff stat on `workspace.list` and `workspace.get` (ADR 0120).",
    ),
    (
        "PULL_REQUEST_PANE_PROTOCOL",
        crate::forge::PULL_REQUEST_PANE_PROTOCOL,
        "`pr.timeline`, `pr.check`, and every check's run and times (ADR 0088).",
    ),
    (
        "WORKSPACE_TERMINALS_PROTOCOL",
        crate::terminals::WORKSPACE_TERMINALS_PROTOCOL,
        "Terminals in a worktree or an unregistered folder, and `worktree.remove`'s `end_terminals` (ADR 0121).",
    ),
    (
        "PLUGIN_CATALOG_PROTOCOL",
        crate::plugins::PLUGIN_CATALOG_PROTOCOL,
        "`plugin.catalog` and `plugin.invoke` (ADR 0115, catalog and invoke).",
    ),
    (
        "ORIGIN_LINK_PROTOCOL",
        crate::workspace::ORIGIN_LINK_PROTOCOL,
        "`origin` on `git.status`, `git.stage`, `git.unstage` and `git.discard` (ADR 0123 step B).",
    ),
    (
        "PLUGIN_SETTINGS_PROTOCOL",
        crate::plugins::PLUGIN_SETTINGS_PROTOCOL,
        "`plugin.settings.read`, `.write` and `.reset` (ADR 0115, \"Settings\").",
    ),
    (
        "PROJECT_WORKSPACE_REGISTRY_PROTOCOL",
        crate::registry::PROJECT_WORKSPACE_REGISTRY,
        "Workspace registry inspection of the selected node.",
    ),
    (
        "OPEN_PROJECT_WORKSPACE_PROTOCOL",
        crate::registry::OPEN_PROJECT_WORKSPACE_PROTOCOL,
        "Open an exact foreground workspace by its directory on the selected node.",
    ),
    (
        "WORKSPACE_SESSION_PROTOCOL",
        crate::registry::WORKSPACE_SESSION_PROTOCOL,
        "Start a chat on the observed registry workspace's backing.",
    ),
    (
        "WORKSPACE_RESTORE_PROTOCOL",
        crate::registry::WORKSPACE_RESTORE_PROTOCOL,
        "A person's restore of an exact retained managed checkout.",
    ),
    (
        "SCHEDULE_ISOLATION_PROTOCOL",
        crate::automation::SCHEDULE_ISOLATION_PROTOCOL,
        "An explicit Local or Worktree policy for a schedule's new session (ADR 0033).",
    ),
    (
        "GUARDED_QUEUE_REMOVE_PROTOCOL",
        crate::conversation::GUARDED_QUEUE_REMOVE_PROTOCOL,
        "`expected_revision` on `session.queue` remove (ADR 0024).",
    ),
    (
        "SCHEDULE_RUN_OUTPUT_PROTOCOL",
        crate::automation::SCHEDULE_RUN_OUTPUT_PROTOCOL,
        "Retained output on an authorized schedule history read (ADR 0033).",
    ),
    (
        "HEARTBEAT_CADENCE_PROTOCOL",
        crate::automation::HEARTBEAT_CADENCE_PROTOCOL,
        "`schedule.update_cadence`, for editing a heartbeat while retaining its owner (ADR 0033).",
    ),
    (
        "ATTENTION_NOTIFICATIONS_PROTOCOL",
        crate::notifications::ATTENTION_NOTIFICATIONS_PROTOCOL,
        "`notification.claim`, terminal attention, `Terminal` presence focus and a window's `notifies` (ADR 0089).",
    ),
    (
        "PLUGIN_SURFACES_PROTOCOL",
        crate::plugins::PLUGIN_SURFACES_PROTOCOL,
        "a catalog entry using `card`, the settings controls or `open_settings` (ADR 0115, \"Surfaces\").",
    ),
    (
        "TERMINAL_PROFILES_PROTOCOL",
        crate::terminal_profiles::TERMINAL_PROFILES_PROTOCOL,
        "The node's terminal profiles in its settings, and `terminal.create`'s `profile` (ADR 0117).",
    ),
    (
        "PROMPT_CONTEXT_PROTOCOL",
        crate::prompt_context::PROMPT_CONTEXT_PROTOCOL,
        "A prompt's `context` and `review` blocks (ADR 0124).",
    ),
    (
        "VESSEL_TOOLS_PROTOCOL",
        crate::mcp::VESSEL_TOOLS_PROTOCOL,
        "The host switch for injecting Vessel tools on future launches (F-L21).",
    ),
    (
        "APPEND_SYSTEM_PROMPT_PROTOCOL",
        crate::settings::APPEND_SYSTEM_PROMPT_PROTOCOL,
        "The host supplement and its private Admin read (F-L23).",
    ),
    (
        "RESTART_RECOVERY_PROTOCOL",
        crate::restart::RESTART_RECOVERY_PROTOCOL,
        "The explicit startup recovery settings read and patch (ADR 0059).",
    ),
    (
        "CHANGE_REQUEST_WATCH_PROTOCOL",
        crate::forge::CHANGE_REQUEST_WATCH_PROTOCOL,
        "Agent PR/MR watches and the chat's Background work monitor list.",
    ),
];

/// The constants of [`PROTOCOLS`], as the end of the declarations file.
#[must_use]
pub fn protocols() -> String {
    let mut text = String::new();
    for (name, version, gates) in PROTOCOLS {
        let value = version.map_or_else(|| "null".to_owned(), |version| version.get().to_string());
        text.push_str("\n/**\n * ");
        text.push_str(gates);
        text.push_str("\n */\nexport const ");
        text.push_str(name);
        text.push_str(" = ");
        text.push_str(&value);
        text.push_str(";\n");
    }
    text
}
