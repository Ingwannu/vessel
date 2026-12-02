# Vessel 1 GPUI workspace desktop actions

## Context

The Electron desktop sends fixed editor target IDs and workspace file locations
from its Open in Editor planner to a platform launcher. GPUI already has a
native target registry, process launcher and file chooser. The TypeScript
daemon may supply directories for several hosts that use the same path
spellings, so a selected directory and server ID are insufficient authorization
for a native action.

## Decision

The shell grants the Files mount local desktop authority only when the app
uses its configured local manager and that mount shares the manager's
connection watch. The action captures the authenticated generation, exact
project, workspace and directory, and the window's current navigation intent.
Before handling any path it reads that workspace from the active daemon
registry, scoped to the exact project. Files rechecks the selection and
document opening when applying delayed results. A routed host or a direct
endpoint keeps the daemon Files features without native desktop controls.

The editor menu uses the fixed target registry from [ADR 0123](0123-open-in-editor-and-reveal.md)
and stores the chosen editor in the private local settings file under the
authenticated Paseo server and project pair. An unset preference uses the
first compatible installed editor. An unavailable explicit choice returns
an error so the user can select a replacement. The source editor passes
the first selected line or the current caret line and column. The selected
editor's supported argument form determines the precision of positioning.

The OS handoff runs on a blocking worker. It requires an accessible canonical
workspace directory, and a file action requires a readable regular file inside
that directory. Local Windows paths must have a drive prefix. A workspace
cannot supply the editor executable. The file manager receives only the
validated directory. Native permission failures and refusal surface in Files.

The GPUI modal selects one file. Before showing it the app confirms local
directory access. On return it checks the registered workspace again and
requires the canonical root to agree with the one captured before the modal.
Files opens the accepted relative path through its authenticated read path.
Cancellation leaves the tree intact. A newer navigation, connection or
document opening invalidates the delayed result.

## Alternatives and consequences

Using the daemon's path directly would give routed hosts and explicit direct
endpoints native authority. A new editor registry or process API would
duplicate the existing platform arguments and exit handling. Reuse keeps no
new dependencies or RPCs. It requires a registry read for each action and a
native chooser service on Linux.

The installed application uses the usual platform dialog on macOS and Windows,
and an XDG FileChooser portal on Linux. No packaging registration changes
are needed. The opt-in `desktop-os-actions` gate owns a synthetic checkout,
per-user app profile and daemon, actual process argv receipts, and a private
GTK portal on the test display. Without an available portal and GTK backend
the chooser rows report an unmet prerequisite. Live native Windows, macOS
and Wayland witnesses require their respective desktop seats.
