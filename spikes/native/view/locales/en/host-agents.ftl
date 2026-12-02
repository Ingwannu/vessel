## Protocol 49 Agents cards. Descriptions match the Vessel Machines page.

# Title of the selected machine's built-in tool injection switch.
host-agents-tools-title = Enable Vessel tools
# Hint below that switch describing the work agents can do with the tools.
host-agents-tools-hint = Agents will be able to manage worktrees, agents and schedules
# Screen-reader name of the tool injection switch.
host-agents-tools-accessible = Inject Vessel tools
# Inline error when the machine refuses to update the switch.
host-agents-tools-refused = Unable to update Vessel tools.
# Title of the selected machine's system prompt settings card.
host-agents-prompt-title = System prompt
# Hint identifying which agent provider receives the prompt.
host-agents-prompt-hint = Adds a system prompt to Codex agents
# Button that opens the system prompt editor.
host-agents-prompt-edit = Edit
# Title of the dialog for editing the extra instructions.
host-agents-prompt-dialog = Append system prompt
# Status while the editor is reading the saved prompt from this machine.
host-agents-prompt-loading = Reading the system prompt…
# Example inside an empty system prompt field.
host-agents-prompt-placeholder = Always keep replies concise.
# Restore the editor draft to the machine's last known saved text.
host-agents-prompt-reset = Reset
# Button that writes the validated draft to the selected machine.
host-agents-prompt-save = Save
# Status label while the selected machine processes the save.
host-agents-prompt-saving = Saving…
# Validation message for text outside the prompt's length or character bounds.
host-agents-prompt-invalid = Use at most 16 KiB of text and avoid control characters other than tabs and line breaks.
# Inline error when the editor cannot read the saved system prompt.
host-agents-prompt-read-failed = Unable to read the system prompt.
# Inline error when the selected machine declines the prompt write.
host-agents-prompt-save-failed = Unable to save the system prompt.
# Error for an authenticated device whose grant lacks the Admin permission.
host-agents-forbidden = This device needs Admin access to change or read this setting.

# Selected machine is unreachable. Ask the user to reconnect.
host-agents-offline = Connect to this machine to manage agents

# Title of the idle agent cleanup switch.
host-agents-idle-title = Release idle agents

# Tooltip explains cleanup and when it is prevented. Preserve the two paragraphs.
host-agents-idle-info = Stops the agent's process while keeping its conversation. Send a message to resume.

    Active work, pending notifications, and provider safety checks prevent cleanup.

# Hint for an hour of inactivity, also shown when cleanup is off.
host-agents-idle-default-hint = Free up memory after an hour of inactivity.

# Hint for custom cleanup delay. $minutes is the host-reported count.
host-agents-idle-minutes = { NUMBER($minutes) ->
    [one] Free up memory after a minute of inactivity.
   *[other] Free up memory after { $minutes } minutes of inactivity.
    }

# Node is too old to change this preference.
host-agents-idle-too-old = This machine's node is too old to change this from the app. Update the node to change it here.

# This device lacks permission to write the cleanup setting.
host-agents-idle-forbidden = This device may not change this machine's settings.

# Node refused the cleanup change. Invite the user to retry.
host-agents-idle-refused = The machine did not take the change. Try again.
