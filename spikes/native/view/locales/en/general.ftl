## Settings General: existing labels and delivery explanations.

# Settings navigation and General page title. Short.
general-title = General

# Accessible label for the native Appearance numeric conversation width input.
general-content-width-field = Content width in pixels

# Placeholder in that field when the legacy full-window width is selected.
general-content-width-full = Full width

# Restores the followed default maximum in the Appearance content width row.
general-content-width-reset = Reset width

# Heading over the send preference rows. Short.
general-sending = Sending

# Label of the physical send-key picker; the chord is typed data. Short.
general-send-shortcut = Send shortcut

# Label of the default delivery-mode picker. Short.
general-default-send = Default send

# Queue delivery-mode choice. Short.
general-queue = Queue

# Steer delivery-mode choice. Short.
general-steer = Steer

# Interrupt delivery-mode choice. Short.
general-interrupt = Interrupt

# Heading over local preference storage. Short.
general-kept = Kept

# Label of the preference storage row. Short.
general-preferences = Preferences

# Status when preferences last only until this app quits. Short.
general-this-launch = This launch only

# Whole hint for queue delivery, including the permission-wait exception.
general-queue-hint = A message sent while the agent works waits, and goes when its turn ends; while a permission request waits, it stops the turn instead.

# Whole hint for steer delivery, including its unsupported-agent fallback.
general-steer-hint = A message sent while the agent works joins its turn, where the agent can take one; otherwise it stops the turn and starts the next.

# Whole hint for interrupt delivery.
general-interrupt-hint = A message sent while the agent works stops its turn and starts the next.

# Whole storage hint. $path is a display path; keep its own line.
general-kept-file =
    Kept by Vessel on this computer, so every launch opens with them.
    { $path }

# Whole explanation when this surface has no place to keep preferences.
general-kept-no-place = Kept until Vessel quits: this computer gives Vessel no place to keep them.

# Whole safe explanation; an arbitrary path-discovery diagnostic is not UI text.
general-kept-no-path = Kept until Vessel quits: the preferences location could not be determined.

# Whole explanation for a newer preferences schema. $path is a display path.
# $version is a numeric schema version, displayed without grouping.
general-kept-newer = Kept until Vessel quits: { $path } was written by a newer Vessel (version { NUMBER($version, useGrouping: "false") }); it is left as it is.

# Safe fallback if the typed storage message cannot be prepared before paint.
general-storage-unavailable = Preference storage information is unavailable.

# The copied-toast label for the preference file path: "Copied { $label }" (layout-copied; Paseo's copiedLabel pattern, a Vessel-only copy).
general-copied-path-label = Preferences path

# Whole unreadable-file recovery. $problem is closed; $path is a display path.
general-kept-unreadable = Kept until Vessel quits: { $path } could not be read ({ $problem ->
        [not-toml] this is not TOML (look for an unclosed quote or bracket, or a line without `=`)
        [not-json] this is not JSON
        [unknown-key] a key this file does not take
        [duplicate-key] a key given twice
        [missing-key] a key this file needs is missing
        [wrong-token] `token` names the file that holds the token, token = { "{" } file = "…" { "}" }, never the token itself
        [wrong-value] a value of the wrong kind
       *[cannot-open] it cannot be opened (check who owns it and its mode)
    }). Fix or remove it, then restart Vessel.

# Whole wrong-type recovery for a known field. $field names only a reader-approved key.
# $path is a display path.
general-kept-unreadable-field = Kept until Vessel quits: { $path } could not be read (`{ $field }` has a value of the wrong kind). Fix or remove it, then restart Vessel.

# Whole unreadable-file recovery. $problem is closed; $path is a display path.
# $line and $column are numeric source positions, displayed without grouping.
general-kept-unreadable-at = Kept until Vessel quits: { $path } could not be read (line { NUMBER($line, useGrouping: "false") }, column { NUMBER($column, useGrouping: "false") }: { $problem ->
        [not-toml] this is not TOML (look for an unclosed quote or bracket, or a line without `=`)
        [not-json] this is not JSON
        [unknown-key] a key this file does not take
        [duplicate-key] a key given twice
        [missing-key] a key this file needs is missing
        [wrong-token] `token` names the file that holds the token, token = { "{" } file = "…" { "}" }, never the token itself
        [wrong-value] a value of the wrong kind
       *[cannot-open] it cannot be opened (check who owns it and its mode)
    }). Fix or remove it, then restart Vessel.

# Whole wrong-type recovery for a known field. $field names only a reader-approved key.
# $path is a display path.
# $line and $column are numeric source positions, displayed without grouping.
general-kept-unreadable-field-at = Kept until Vessel quits: { $path } could not be read (line { NUMBER($line, useGrouping: "false") }, column { NUMBER($column, useGrouping: "false") }: `{ $field }` has a value of the wrong kind). Fix or remove it, then restart Vessel.

# Title of the desktop setup wizard and its Settings General row.
general-setup-title = First-run setup

# Description beside the button that restarts the wizard from Appearance.
general-setup-hint = Walk through appearance, providers, projects and phone pairing again.

# Settings General button that reopens the wizard, including after completion.
general-setup-reopen = Show setup again

# Button that returns to the wizard after using a linked settings screen.
general-setup-resume = Resume setup

# Wizard action for completing setup without visiting the other steps.
general-setup-skip = Skip setup

# Wizard navigation to the previous step.
general-setup-back = Back

# Wizard primary action before the final step.
general-setup-continue = Continue

# Wizard primary action on the final step, recording completion.
general-setup-finish = Finish

# Wizard step for choosing the visual theme.
general-setup-appearance = Appearance

# Wizard step for connecting a Vessel host.
general-setup-machine = Host

# Explanation on the step that opens Vessel's existing pairing screen.
general-setup-machine-hint = Pair with a Vessel host to use its providers and projects.

# Wizard button that goes to the host pairing screen.
general-setup-machine-action = Pair a host

# Wizard step for reviewing the selected host's providers.
general-setup-providers = Providers

# Explanation on the step that links to the host's Providers settings.
general-setup-providers-hint = Check which providers are available and review their sign-in instructions.

# Wizard button that opens the host's Providers settings.
general-setup-providers-action = Open Providers settings

# Wizard step for managing the selected host's projects.
general-setup-projects = Projects

# Explanation on the step that links to existing project management.
general-setup-projects-hint = Add a project folder on your host or review the projects already set up.

# Wizard button that opens the host's Projects settings.
general-setup-projects-action = Open Projects settings

# Wizard step for reviewing the selected host's orchestration tools.
general-setup-tools = Orchestration

# Explanation on the step that links to the host's Agents settings.
general-setup-tools-hint = Review the tools your host makes available to agents.

# Wizard button that opens the host's Agents settings.
general-setup-tools-action = Open Agents settings

# Final desktop wizard step for adding a phone to the selected host.
general-setup-phone = Phone

# Explanation on the step that links to the host's Devices settings.
general-setup-phone-hint = Open Devices to invite your phone to this host.

# Wizard button that opens the host's Devices settings.
general-setup-phone-action = Open Devices settings

# Row label identifying the prior app's export, alongside the import action.
general-previous-settings-file = Paseo settings file

# Row label for the current app's defaults, alongside the restore action.
general-app-settings-defaults = App defaults

# Button selecting a JSON document exported from the old app settings store.
general-import-previous-settings = Import previous settings

# Explains where imported settings come from and that they replace local ones.
general-import-previous-hint = Choose a Paseo settings JSON file to replace the preferences on this computer.

# Opens the confirmation and labels its destructive action.
general-restore-defaults = Restore defaults

# Explains the scope of the reset and what it preserves.
general-restore-defaults-hint = Restore all app preferences on this computer? Your hosts, projects, and conversations will remain.

# Secondary button dismissing the reset confirmation without a write.
general-restore-cancel = Cancel

# One of two app preference operations is still writing.
general-app-settings-saving = Saving preferences…

# Both app preference operations share this positive disk acknowledgement.
general-app-settings-saved = Preferences saved.

# The local store or its command queue is unavailable. Nothing has changed.
general-app-settings-unavailable = Preferences could not be saved right now.

# The chooser or input file could not be opened.
general-app-settings-read-import = The selected preferences file could not be read.

# The selected file was invalid or over the supported import size.
general-app-settings-invalid-import = Choose a valid Paseo settings JSON file up to 512 KiB.

# The destination has become unreadable and must be preserved.
general-app-settings-read-current = The current preferences file could not be read and was left as it is.

# The atomic write did not complete. Keep the displayed settings.
general-app-settings-write-failed = Preferences could not be written. Your previous settings are still in use.
