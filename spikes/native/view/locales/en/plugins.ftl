## Settings › Plugins (ADR 0115): a machine's plugins, in Paseo's words
## (settings.plugins.*) with "machine" for its "host", as the page's
## section says them. $id is an installation id such as "night".

# Section heading above the page's cards; keep short. No values.
plugins-title = Plugins

# Warning title at the top of the page. No values.
plugins-trusted-title = Plugins are trusted code

# Warning text under its title. No values.
plugins-trusted-description = They run on this machine without sandboxing. Install only code you trust.

# Row title of the machine-wide switch; keep short. No values.
plugins-global-title = Enable plugins

# Hint under the machine-wide switch. No values.
plugins-global-hint = Global switch for every configured plugin

# Label above the install field; keep short. No values.
plugins-source-label = Plugin source

# Placeholder of the install field: the one source this protocol installs. No values.
plugins-source-placeholder = Directory on this machine, ~/… or /…

# Button that installs the field's source; keep short. No values.
plugins-install = Install plugin

# The install button while it installs; keep short. No values.
plugins-installing = Installing…

# Status badge of a running plugin; keep short. No values.
plugins-status-running = running

# Status badge of a disabled plugin; keep short. No values.
plugins-status-disabled = disabled

# Status badge of a plugin that could not start; keep short. No values.
plugins-status-failed = failed

# A row's "…" menu: its name, and its title as a sheet on a phone. $id is the installation.
plugins-menu = Actions for { $id }

# Spoken name of a row's switch while the plugin is off: what pressing it does.
plugins-switch-enable = { $id }: Enable

# Spoken name of a row's switch while the plugin is on.
plugins-switch-disable = { $id }: Disable

# Menu row that reloads a plugin from disk; keep short. No values.
plugins-reload = Reload

# The reload row while it reloads; keep short. No values.
plugins-reloading = Reloading…

# Status and reload action for an open plugin settings document.
plugins-document-loading = Loading settings…

# Inline status while the chosen plugin setting is being saved. Keep short. No values.
plugins-document-saving = Saving settings…

# Inline warning when the plugin settings document cannot be opened. No values.
plugins-document-invalid = The settings document could not be read.

# Button that reads the current values and revision from the plugin host. Keep short. No values.
plugins-document-reload = Reload settings

# Menu row, and the confirmation's button, that removes a plugin; keep short. No values.
plugins-remove = Remove

# The remove row while it removes; keep short. No values.
plugins-removing = Removing…

# Menu row that opens a plugin's logs; keep short. No values.
plugins-logs = Logs

# Note after an install. $id is the installation made.
plugins-installed = Installed { $id }

# Note after a reload.
plugins-reloaded = Reloaded { $id }

# Note after a plugin's switch was turned on.
plugins-enabled = Enabled { $id }

# Note after a plugin's switch was turned off.
plugins-disabled = Disabled { $id }

# Note after a removal.
plugins-removed = Removed { $id }

# Note after a removal was cancelled.
plugins-kept = Kept { $id }

# Note after the machine-wide switch was turned on. No values.
plugins-global-enabled = Plugins enabled

# Note after the machine-wide switch was turned off. No values.
plugins-global-disabled = Plugins disabled

# Title of the removal question.
plugins-remove-title = Remove { $id }?

# Text of the removal question. No values.
plugins-remove-message = This removes the configuration. The source directory is not deleted.

# The removal question's button that keeps the plugin; keep short. No values.
plugins-cancel = Cancel

# Warning title while the machine is not connected. No values.
plugins-offline-title = Plugin host is offline

# Warning text under it. No values.
plugins-offline-description = Reconnect to this machine to manage its plugins.

# Warning title for a machine whose Vessel predates the plugin calls. No values.
plugins-update-title = Update this machine to manage plugins

# Shown while the list is first read. No values.
plugins-loading = Loading plugins…

# Error title when the list could not be read; the reason follows. No values.
plugins-error-title = Unable to load plugins

# Button that reads the list again; keep short. No values.
plugins-retry = Retry

# Shown when nothing is installed. No values.
plugins-empty = No plugins configured

# A row's source line. $path is the directory on the machine.
plugins-directory = Directory: { $path }

# Title of a plugin's logs dialog.
plugins-logs-title = Logs: { $id }

# The logs dialog before the first answer. No values.
plugins-logs-loading = Loading logs…

# Button that reads the logs again; keep short. No values.
plugins-logs-refresh = Refresh

# The logs' Refresh while it reads; keep short. No values.
plugins-logs-refreshing = Refreshing…

# Error title when the logs could not be read; the reason follows. No values.
plugins-logs-error-title = Unable to load plugin logs

# The logs dialog when the plugin wrote nothing. No values.
plugins-logs-empty = No plugin output yet

# Why a call failed: no connection, so nothing was sent. No values.
plugins-problem-offline = The machine is not connected. Check that it is on and Vessel is running there.

# Why a call failed: the connection dropped while waiting. No values.
plugins-problem-dropped = The connection dropped before the answer; it may or may not have happened.

# Why a call failed: no answer in time. No values.
plugins-problem-timed-out = The machine did not answer in time; it may or may not have happened.

# Why a call failed: the machine's Vessel has no such call. No values.
plugins-problem-unsupported = That machine runs an older Vessel; update it to use this.

# Why a call failed, when the node gave a code but no words. $code is the wire code, such as "forbidden".
plugins-problem-refused = The machine refused it ({ $code }).

# A plugin screen whose machine is not connected (Paseo's "Plugin host is offline.", with "host" read as "machine"). No values.
plugins-screen-offline = Plugin machine is offline.

# A plugin screen that no running plugin declares (Paseo's words). No values.
plugins-screen-unavailable = This plugin surface is unavailable.

# The button that closes a plugin screen (Paseo's "Close plugin"). No values.
plugins-screen-close = Close plugin

# The tooltip on that button (Paseo's "Close"); the button's name stays "Close plugin". No values.
plugins-screen-close-tip = Close

# The line at the top of a plugin screen on a device without admin. $machine is the machine's name.
plugins-screen-read-only = Changing this needs admin access to { $machine }.

# An independent read of configured plugin statuses failed on the v1 host.
plugins-paseo-installations-failed = Unable to load configured plugins

# The v1 daemon’s live contribution catalog could not be read.
plugins-paseo-catalog-failed = Unable to load the daemon’s contribution catalog

# Both plugin discovery requests succeeded and found no rows.
plugins-paseo-empty = No plugins found on this host

# A live v1 plugin supplies a React client bundle. It can be used in the Electron app.
plugins-paseo-client-bundle = Client bundle available in Electron

# The v1 daemon lists this plugin with an empty client bundle.
plugins-paseo-daemon-only = Daemon-only plugin

# The v1 daemon published the plugin but client bundle availability is unknown.
plugins-paseo-catalog-entry = Published by the daemon

# Button to leave a plugin’s log view and return to the inventory.
plugins-paseo-back = Back to plugins

# Label on a log line from the process’s stdout stream.
plugins-paseo-stdout = Standard output

# Label on a log line from the process’s stderr stream.
plugins-paseo-stderr = Standard error

# Button to enable the selected configured v1 plugin.
plugins-paseo-enable-action = Enable

# Button to disable the selected configured v1 plugin.
plugins-paseo-disable-action = Disable

# A plugin enable or disable request is awaiting the v1 daemon's answer.
plugins-paseo-changing = Changing plugin…

# The v1 daemon returned a definite refusal of the plugin action.
plugins-paseo-change-refused = The daemon refused the plugin change.

# Transport or response failure left the plugin action unconfirmed. The current state is read again.
plugins-paseo-change-unconfirmed = The plugin change could not be confirmed. Check its current status.

# Title of the native host-agents/main contribution.
plugins-paseo-native-host-agents = Host agents

# Title of the native sidebar-views/workspaces contribution.
plugins-paseo-native-workspace-sidebar = Example workspaces

# Title of the native local-example/counter workspace panel.
plugins-paseo-native-counter = Plugin counter

# Action on the host-agents native screen.
plugins-paseo-native-list-agents = List selected host agents

# Result when the selected host reports there is no next page.
plugins-paseo-native-agent-count = Agents returned by this host: { $count }

# Result when the selected host indicates that further agents exist.
plugins-paseo-native-page-count = Agents on the first page: { $count }

# Action that increments this panel’s current integer via the daemon plugin.
plugins-paseo-native-increment = RPC counter: { $value }

# The counter example declares workspace context.
plugins-paseo-native-choose-workspace = Open a workspace to use this plugin panel.

# A known contribution action is awaiting the selected daemon.
plugins-paseo-native-request-pending = Waiting for the daemon…

# The selected native contribution’s request failed.
plugins-paseo-native-read-failed = Could not complete the plugin request.

# Project section in the native plugin workspace sidebar.
plugins-paseo-native-projects = Projects

# Workspace section in the native plugin workspace sidebar.
plugins-paseo-native-workspaces = Workspaces

# No directory selection in the workspace sidebar.
plugins-paseo-native-choose-project = Select a project.

# The selected host returned no projects.
plugins-paseo-native-no-projects = No projects on this host.

# The selected project has no active workspaces.
plugins-paseo-native-no-workspaces = No active workspaces in this project.

# Load the selected daemon’s next opaque workspace cursor.
plugins-paseo-native-more = Load more workspaces

# Error for the install directory input.
plugins-paseo-market-absolute-path = Enter an absolute directory on the host.

# Saved host-wide switch now enabled.
plugins-paseo-market-activated = Plugins are enabled on this host.

# Confirm the host-wide code trust action.
plugins-paseo-market-confirm-host = Trust and enable plugins

# Confirm installing the identified reviewed listing or host directory.
plugins-paseo-market-confirm-install = Trust and install

# The host changed the settings revision during editing.
plugins-paseo-market-conflict = Settings changed on the host. Reload the settings before saving again.

# Open directory-based installation.
plugins-paseo-market-directory = Install from directory

# The registered display settings screen.
plugins-paseo-market-display = Display settings

# The name field in the display settings.
plugins-paseo-market-display-title = Title

# Where the client bundle's screens and settings can be opened.
plugins-paseo-market-electron = Open this plugin’s screens and settings in Electron.

# The daemon's registry returned zero listings.
plugins-paseo-market-empty = No plugins in this host’s gallery.

# A plugin operation failed without known details.
plugins-paseo-market-failed = The plugin request failed.

# Navigate to reviewed registry listings.
plugins-paseo-market-gallery = Plugin gallery

# Caption for the group-by choice.
plugins-paseo-market-group = Group by

# Choice for no grouping.
plugins-paseo-market-group-none = No grouping

# Turn the draft's metadata setting off.
plugins-paseo-market-hide-metadata = Hide metadata

# The selected daemon's global setting is off.
plugins-paseo-market-host-off = Plugins are turned off on this host.

# Confirmation body for the global plugin switch.
plugins-paseo-market-host-trust = Enabling plugins lets all enabled installations run trusted code on this host.

# Read the directory manifest on the selected host.
plugins-paseo-market-inspect = Inspect directory

# Install acknowledgement from the daemon.
plugins-paseo-market-installed = Installation confirmed by the host.

# Settings validation failed at the daemon or in the title field.
plugins-paseo-market-invalid-display = Enter a title of 1 to 40 characters and check the display settings.

# Open an installed plugin's detail.
plugins-paseo-market-open = Open

# Label for an absolute path on the daemon machine.
plugins-paseo-market-path = Absolute directory on the host

# Waiting on a daemon operation with its action disabled.
plugins-paseo-market-pending = Waiting for the host…

# The selected connection's authorization rejected an operation.
plugins-paseo-market-permission = The host denied permission. Use an authorized admin connection.

# A plugin failed to reach running after Reload.
plugins-paseo-market-reload-failed = The plugin did not reach Running. Check its logs.

# The daemon confirmed the installed plugin's reload.
plugins-paseo-market-reloaded = The host reloaded the plugin.

# Prefix next to the registry's review date.
plugins-paseo-market-reviewed = Registry review date

# Save the example host settings.
plugins-paseo-market-save = Save settings

# The daemon confirmed a revisioned settings change.
plugins-paseo-market-saved = Settings saved.

# Turn the draft's metadata setting on.
plugins-paseo-market-show-metadata = Show metadata

# The selected daemon does not advertise the capability.
plugins-paseo-market-unavailable = This host does not advertise this plugin capability.

# An operation timed out or was interrupted, so reread the host state before retrying.
plugins-paseo-market-uncertain = The host did not confirm the change. Reconnect if needed and refresh the installed list before trying again.
