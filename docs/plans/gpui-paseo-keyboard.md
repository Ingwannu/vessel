# Vessel 1.0 GPUI command center and keyboard shortcuts

The desktop window owns one keyboard interceptor and the retained command
center. The command center uses the GPUI kit's search field, scrollable
command frame, rows, and focus restoration. Its workspace results come
from the current authenticated host's mounted Projects directory. Existing
project and workspace selection operations update the shell's shared
selection, so navigation preserves mounted pages and agent drafts.

## Decision

Reuse the native shortcut registry, multi-step engine, capture validation,
and stable binding IDs. Independent accelerators for this shell would cause
an unassigned default to keep running through a second handler and create
another preference format. The Settings entry point and searchable help use
the same dispatched bindings. The desktop preference writer commits a
typed edit to the existing native app settings and publishes the result.
An empty binding list unassigns, while Reset removes that override.
Recording and cancellation never write. A conflicting capture leaves both
bindings unchanged.

The desktop claims a key only when it can run the typed action, or while a
supported multi-step sequence is awaiting a later key. IME composition,
character-preferred input, native editing keys, terminals, and other overlay
input retain ownership. An editable field can still invoke the normal
platform accelerator for Command Center or Settings. Those editor exceptions
require a single-step binding. Terminal focus accepts only the reserved platform navigation chords for
actual tabs. The desktop disables Terminal's standalone defaults while
this global owner is installed, so an explicit unassignment stays inert.
Terminal tabs get first opportunity on the Terminal route. Other routes
use the host's mounted workspace tab controller.

The command center uses its own arrow, Enter,
and Escape handling while open and restores the prior live focus on close.

The initial command results cover routes, registered projects, the selected
project's loaded workspace rows, and Keyboard Shortcuts. Search matches the
display title and project, with daemon paths kept outside search text. Host
and workspace identity are checked against the current mounted directory at
execution. Number and relative workspace navigation use the same ordered
directory rows as the UI. The command center does not start a workspace
registry fetch of its own.

## Reference and aggregate verification

Vessel 1.0 pin `7d74ecb74` includes
`packages/desktop/e2e/keyboard-shortcut-unassign.spec.ts` for default,
clear, reload, capture, reset, and numeric binding semantics. Relative
desktop tabs are covered by
`packages/desktop/e2e/workspace-tab-relative-navigation.spec.ts`.
Command center workspace navigation and matching are in
`packages/app/e2e/browser/command-center-workspaces.spec.ts`.
The shared shortcut defaults are in `packages/app/src/keyboard/keyboard-shortcuts.ts`.

1. Start the integrated GPUI shell using a disposable preference directory
   and isolated daemon with two workspaces in one project. Open a workspace
   and enter an unsent draft. Open Command Center with Ctrl+K or Cmd+K,
   filter to the second workspace, navigate by arrows, and choose with Enter.
   Return to the first agent and verify the draft still contains its text.
   Exercise Escape returning focus, ordinary typed characters, and IME
   composition in the real editor. Repeat with a routed host containing a
   separate workspace directory.
2. Press Shift+? on a non-editable surface to show shortcuts. Use Settings
   > Keyboard Shortcuts to unassign that row. Reopen help through its
   Settings/Command Center entry, and check Not set. Verify the old chord is
   inert. Quit the app, start a new process on the same preference directory,
   and verify unassignment and inertness again.
3. Bind Alt+Shift+K to Show keyboard shortcuts, save with Done, and verify
   the new chord opens help while Shift+? remains inert. Restart and
   repeat. Reset to re-enable Shift+? and verify the old override is gone.
   Exercise Cancel, bare Backspace removing a step, and a conflict refusing
   to save. A jump binding must end in 1–9 and keeps the digit range.
4. Check Ctrl/Cmd plus brackets and workspace number shortcuts on loaded
   neighbors and with no workspace selected. Editing and terminal focus
   must preserve their own keys when desktop navigation is unhandled.
   On macOS, verify Cmd+Shift+brackets change actual tabs and Alt+Shift+
   brackets stay inert. On Linux/Windows, verify Alt+Shift+brackets.
   Check an exact numeric jump, with terminal tabs taking priority on the
   Terminal route. Clear a relative binding and verify that terminal focus
   does not reactivate the fallback. Verify that shortcut changes leave daemon configuration
   untouched. Aggregate checks run on the writer's approved build seat.

File content and agent-title search, cross-host results, and settings
sections or pane actions without an adopted owner remain outside this
command center slice. Native macOS and Windows behavior needs the mounted
platform witnesses from the aggregate.
