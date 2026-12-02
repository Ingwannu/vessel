## Workspace tabs and pane controls. Labels are shared by wide and compact views.
# Workspace tab or pane control; keep short.
layout-new-tab = New tab
# Workspace tab or pane control; keep short.
layout-new-agent = New agent
# Workspace tab or pane control; keep short.
layout-files = Files
# Workspace tab or pane control; keep short.
layout-changes = Changes
# Workspace tab or pane control; keep short.
layout-close = Close
# Workspace tab or pane control; keep short.
layout-close-pane = Close pane
# Workspace tab or pane control; keep short.
layout-close-others = Close other tabs
# Workspace tab or pane control; keep short.
layout-close-left = Close to the left
# Workspace tab or pane control; keep short.
layout-close-right = Close to the right
# Workspace tab or pane control; keep short.
layout-split-right = Split pane right
# Workspace tab or pane control; keep short.
layout-split-down = Split pane down
# Workspace tab or pane control; keep short.
layout-copy-id = Copy ID
# Workspace tab or pane control; keep short.
layout-copy-path = Copy path
# Workspace tab or pane control; keep short.
layout-rename = Rename
# Workspace tab or pane control; keep short.
layout-reload = Reload agent
# Workspace tab or pane control; keep short.
layout-tabs = Tabs
# Workspace tab or pane control; keep short.
layout-menu = Tab actions
# Workspace tab or pane control; keep short.
layout-maximize = Maximize pane
# Workspace tab or pane control; keep short.
layout-restore = Restore pane
# Workspace tab or pane control; keep short.
layout-promote = Open as tab
# Workspace tab or pane control; keep short.
layout-unavailable = Workspace layout could not be restored.
# Workspace tab or pane control; keep short.
layout-modified = Save or discard the modified file before closing it.
# Workspace tab or pane control; keep short.
layout-refused = This layout action is unavailable.

# Missing panel capability notice in a retained tab.
layout-panel-unavailable = This panel is unavailable on this host.

# Tab rename modal label or failure; retain user input.
layout-rename-field = Title
# Tab rename modal label or failure; retain user input.
layout-rename-save = Rename
# Tab rename modal label or failure; retain user input.
layout-cancel = Cancel
# Tab rename modal label or failure; retain user input.
layout-rename-busy = Renaming…
# Tab rename modal label or failure; retain user input.
layout-rename-offline = Connect this host before renaming.
# Tab rename modal label or failure; retain user input.
layout-rename-timeout = The host did not confirm the rename. Check the current title before retrying.
# Tab rename modal label or failure; retain user input.
layout-rename-queue = The request queue is busy. Try again.
# Tab rename modal label or failure; retain user input.
layout-rename-failed = The host refused this rename. Your entered title has been kept.
# Tab rename modal label or failure; retain user input.
layout-rename-malformed = The host returned an unexpected rename result.
# Rename refusal when the captured authenticated owner no longer matches.
layout-rename-node-changed = This host identity changed. Reopen the original session before renaming.
# The pane header's "…" menu button (Paseo's workspace.git.actions.moreActions).
layout-more-actions = More actions
# New-tab menu item: a new agent (Paseo's workspace.tabs.fallback.agent).
layout-launch-agent = Agent
# New-tab menu item: a new terminal (Paseo's workspace.tabs.fallback.terminal).
layout-launch-terminal = Terminal
# New-tab menu item: the working diff (Paseo's panels.diff.diffLabel).
layout-launch-diff = Diff
# New-tab menu item: a browser (Paseo's workspace.tabs.fallback.browser).
layout-launch-browser = Browser
# New-tab menu item: the workspace's pull request (Paseo's panels.pullRequest.label).
layout-launch-pull-request = Pull request
# Compact header: the tab switcher's accessible name (Paseo's workspace.tabs.switcher.trigger).
layout-switch-tabs = Switch tabs ({ $count } open)
# Compact header: the tab switcher sheet's title (Paseo's workspace.tabs.switcher.title).
layout-workspace-tabs = Workspace tabs
# Tab switcher footer: a new terminal tab (Paseo's workspace.header.actions.newTerminal).
layout-new-terminal = New terminal
# Compact header: the workspace "…" menu (Paseo's workspace.header.actions.workspaceActions).
layout-workspace-actions = Workspace actions
# Workspace actions: copy the session's folder (Paseo's workspace.header.actions.copyPath).
layout-copy-workspace-path = Copy workspace path
# Tab switcher row menu: copy the agent's id (Paseo's workspace.tabs.menu.copyAgentId).
layout-copy-agent-id = Copy agent id
# Tab switcher row menu: close the tabs listed above this one (Paseo's closeAbove).
layout-close-above = Close tabs above
# Tab switcher row menu: close the tabs listed below this one (Paseo's closeBelow).
layout-close-below = Close tabs below
# Tab switcher row: the accessible name of its "…" (Paseo's workspace.tabs.menu.openFor).
layout-tab-menu-for = Open menu for { $label }
# Compact header: the code panel toggle while the panel is closed (Paseo's explorerSidebar.open).
layout-explorer-open = Open Explorer sidebar
# Compact header: the code panel toggle while the panel is open (Paseo's explorerSidebar.close).
layout-explorer-close = Close Explorer sidebar
# Rename dialog title for a session (Paseo's workspace.tabs.menu.renameAgent).
layout-rename-agent = Rename agent
# Tab menu: copy the command that resumes the agent in its own CLI (Paseo's workspace.tabs.menu.copyResumeCommand).
layout-copy-resume-command = Copy resume command
# Tab menu: copy the terminal's id (Paseo's workspace.tabs.menu.copyTerminalId).
layout-copy-terminal-id = Copy terminal id
# Tab menu: copy the file's path (Paseo's workspace.tabs.menu.copyFilePath).
layout-copy-file-path = Copy file path
# The copied toast (Paseo's common.states.copiedLabel); $label is a copied-* label here or another area's (sessions, general, diagnostics).
layout-copied = Copied { $label }
# The copied-toast label for an agent's id (Paseo's workspace.tabs.toasts.agentIdCopiedLabel).
layout-copied-agent-id = Agent ID
# The copied-toast label for a terminal's id (Paseo's terminalIdCopiedLabel).
layout-copied-terminal-id = Terminal ID
# The copied-toast label for a file's path (Paseo's filePathCopiedLabel).
layout-copied-file-path = File path
# The copied-toast label for a resume command, lower case after "Copied" (Paseo's resumeCommandCopiedLabel).
layout-copied-resume-command = resume command
# The copied-toast label for the workspace's path (Paseo's workspace.header.toasts.workspacePathCopiedLabel).
layout-copied-workspace-path = Workspace path
# Toast: the agent has not named its own session yet (Paseo's workspace.tabs.toasts.resumeIdUnavailable).
layout-resume-id-unavailable = Resume ID not available
# Toast: the agent's CLI has no known resume command (Paseo's resumeCommandUnavailable).
layout-resume-command-unavailable = Resume command not available
# Tab menu: start the agent again on its conversation, picking up skills, MCPs and login (Paseo's workspace.tabs.menu.reloadAgent).
layout-reload-agent = Reload agent
# Tab menu: Reload agent's tooltip (Paseo's workspace.tabs.menu.reloadAgentTooltip).
layout-reload-agent-tooltip = Reload agent to update skills, MCPs or login status.
# Toast while the host reloads the agent, until its answer (Paseo's workspace.tabs.toasts.reloadingAgent).
layout-reloading-agent = Reloading agent...
# Toast: the agent was reloaded (Paseo's workspace.tabs.toasts.reloadedAgent).
layout-reloaded-agent = Reloaded agent
# Toast: the reload failed and the host gave no words (Paseo's workspace.tabs.toasts.failedToReloadAgent).
layout-failed-to-reload-agent = Failed to reload agent
# Toast: Reload agent pressed while the session's host is not connected (Paseo's workspace.terminal.hostDisconnected).
layout-host-disconnected = Host is not connected
# Rename dialog: the title is empty (Paseo's common.errors.nameRequired).
layout-name-required = Name is required
# Rename dialog: Rename's label while the rename waits for the host (Paseo's renameModal.saving).
layout-rename-saving = Saving...
# Rename dialog: a rename failed without the host's words (Paseo's common.errors.unableToSave).
layout-unable-to-save = Unable to save
# New tab panel: the terminal profiles group's label (Paseo's
# workspace.tabs.actions.terminalProfilesMenu).
layout-terminal-profiles = Terminal profiles
# New tab panel: the terminal profiles group's pencil, its accessible name
# (Paseo's workspace.tabs.actions.editTerminalProfiles).
layout-edit-profiles = Edit profiles

# Workspace actions menu item and title of the workspace display-name dialog.
layout-rename-workspace = Rename workspace
# Button in the rename dialog that clears the custom name and restores the default.
layout-reset-workspace-name = Reset to default
# Placeholder for the workspace display-name input in the rename dialog.
layout-workspace-name-field = Workspace name
# Success toast after the host confirms a workspace rename or reset.
layout-workspace-name-saved = Workspace name saved
# Inline error when the host has not confirmed the rename or reset. The input stays editable.
layout-workspace-name-unconfirmed = The host did not confirm the workspace name change.
