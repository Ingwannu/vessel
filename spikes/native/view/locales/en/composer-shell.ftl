## Composer shell, fullscreen and command menus. Reference: Paseo composer/input
## and agentAutocomplete. Keep button labels short; error sentences are complete.

# Expand control on a compact multi-line composer.
composer-shell-fullscreen = Fullscreen
# Collapse control in the fullscreen editor.
composer-shell-exit-fullscreen = Exit fullscreen
# Accessible name of the ordinary chat editor.
composer-shell-chat-input = Message agent...
# Accessible name when the same editor becomes terminal input.
composer-shell-terminal-input = Terminal prompt
# Built-in /exit description in autocomplete.
composer-shell-client-exit = Archive the current agent
# Built-in /clear description in autocomplete.
composer-shell-client-clear = Archive this agent and start a fresh draft
# Draft menu before a workspace has been chosen.
composer-shell-choose-project = Choose a project to see commands
# Draft menu before a provider/model has been chosen.
composer-shell-choose-model = Select a model to see commands
# Pending provider command discovery.
composer-shell-commands-loading = Loading commands...
# A failed discovery, before retry. No provider stderr is embedded here.
composer-shell-commands-failed = Failed to load commands
# Composer whose owning create flow preserves and locks its draft while submitting.
composer-shell-submit-locked = Sending...
# Editor retained in a view-only context.
composer-shell-read-only = This conversation is read-only.
# File/image link lookup did not find a target in the authorized workspace.
composer-shell-link-not-found = No matching file was found in this workspace.
# A file target belongs outside every root the Files area may open.
composer-shell-link-outside = This file is outside the available workspace folders.
# A provider error retains a typed reason for retranslation. $reason chooses
# a complete sentence and never contains a node error or an untrusted path.
composer-shell-command-problem = { $reason ->
    [unsupported] This provider does not expose a command catalog.
    [version] Update Vessel on this device and the machine to load commands.
    [access] This device is not allowed to load commands.
    [disconnected] Connect to this machine to see commands.
    [invalid] The draft settings could not be used to load commands.
   *[unavailable] Commands could not be loaded. Try again.
    }

# Heading above the composer for a new conversation.
composer-shell-draft-welcome = What do you want to work on?

# Example instruction shown as a placeholder, never sent automatically.
composer-shell-draft-example-test = Fix a failing test in this project

# Example instruction shown as a placeholder, never sent automatically.
composer-shell-draft-example-structure = Explain how this project is structured

# Example instruction shown as a placeholder, never sent automatically.
composer-shell-draft-example-plan = Plan the next step for this feature

# Example instruction shown as a placeholder, never sent automatically.
composer-shell-draft-example-bug = Find and fix a bug in this project

# Name of the machine’s home folder in the location picker.
composer-shell-draft-home = Home folder

# Empty new-session composer. $key is the displayed keyboard chord that starts a session.
composer-shell-draft-placeholder = What should the agent do? ({ $key } starts)

# Empty existing-session composer. $key is the displayed keyboard chord that sends a message.
composer-shell-session-placeholder = Ask the agent… ({ $key } sends)
