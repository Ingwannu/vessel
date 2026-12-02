# 0145. Paseo terminal attachments in GPUI

**Status** Proposed for the private Vessel 1.0 desktop integration.

## Purpose and constraints

The GPUI desktop needs to open, observe and close shells on a selected
Paseo workspace, including workspaces that have no open agent. Paseo has
opaque terminal and workspace IDs. Its authenticated WebSocket multiplexes
correlated JSON, subscription updates and terminal frames. A slot can be
reused and has meaning only within its connection generation.

## Decision

- The GPUI terminal page receives its Paseo host client and workspace
  selection from the shell. The link adapter uses the daemon's workspace ID
  and directory for a terminal collection observation. It uses the daemon's
  terminal ID for create receipts, attachment and explicit close.
- The attachment registers for transport events before it requests a slot
  and advances through the matching JSON receipt before accepting binary
  frames. This ordering protects against a late frame from an earlier
  attachment using the same slot. It releases the observation on tab
  switch and workspace or connection change. Closing a shell requires
  confirmation in the page.
- The app runtime owns the existing VT parser and passes a screen snapshot
  to the existing GPUI terminal grid. Replay starts with the daemon's
  dimensions and preserves decoder state across chunks. The daemon owns PTY
  query replies. The app feeds both replay and live bytes through the
  parser's silent path so selecting the same shell from two clients still
  yields one reply.
- The view measures its canvas. Focus claims the PTY's size, and later
  fits send updates after the resize settles. Input, including IME commits
  and bracketed paste, uses the selected terminal's slot. Queued inputs
  share the native terminal paste byte limit. The input queue drops a new
  action when it is full and shows the failure.
- A missed broadcast frame requires a fresh snapshot. The client requests
  a shorter visible replay on recovery to reduce the risk of losing another
  frame while restoring retained history. Reconnect initially requests the
  full replay again for the selected surviving shell.

## Alternatives and consequences

Reusing the Rust-node terminal event log would require assigning cursor
sequences to a stream that exposes ANSI snapshots and live bytes. A raw
append-only view would lose the screen replacement boundary when a daemon
replays during catch-up. The dedicated link adapter preserves both
boundaries and reuses the native parser, key encoding, scrollback and grid
without running a Rust node.

The terminal page keeps one active output attachment and remembers each
recent workspace's open tabs and selection by daemon ID. Selecting
another shell detaches output and leaves the shell running. A recently
rendered screen can remain visible during reattach. Only the complete
replacement replay becomes the next screen, so interim replay bytes
cannot duplicate cached output. The daemon's retained history is the
authority when a tab is reopened or a connection is restored. Queued
actions from earlier generations are discarded.

Relative terminal tab navigation uses Cmd+Shift+brackets on macOS
and Alt+Shift+brackets on Linux and Windows. The worker resolves the
target in current tab order so repeated moves wrap correctly while
each attachment is restored. The shared desktop shortcut dispatcher
can take ownership of these bindings and use the same step and jump
actions. This prevents the terminal defaults from reviving an
explicitly unassigned shortcut.

The terminal profile drawer uses the selected host's advertised
`terminalProfiles`. The terminal menu launches without a prompt, using
Paseo's empty-prompt argument substitution through
`create_terminal_request`. Keeping the command and argument vector at
the Link edge also avoids passing them through shell interpolation.

The workspace script drawer uses the daemon's list, start and stop
operations. It uses a script receipt's terminal ID for output, through
the same stream and native parser as a shell. A separate owned events
subscription invalidates script status and profiles without blocking
initial terminal attachment. Run and Stop results are reconciled on the
terminal worker, which prevents an earlier push from replacing a later
receipt.

Tab memory is bounded to the mounted host. Up to three recent frames
are cached for the current workspace. Pane splits, terminal find and
mouse-selection actions are outside this page's scope. The integration
writer owns the combined build and isolated daemon gate. Electron
remains the shipped default.

## Validation

In the integrated GPUI build, pick a workspace, create a shell, send a
command whose expected output differs from its echoed input, and check
the grid. Change the measured window size and confirm the selected PTY's
size. Open a terminal from another client, switch terminals, disconnect
and reopen the connection, and confirm the correct shell is restored.
Cancel one close confirmation, then confirm a close and verify the shell
is removed from the daemon's list. The link unit cases cover frame slots,
opcode families, replay metadata and preservation of split ANSI bytes.

For workspace tabs, keep two shells open, switch between them and detach
one. Reopen it and verify the original terminal ID and output produced
during detachment. Interrupt the authenticated transport while keeping
the daemon and PTY alive. After reconnect, verify that the same ID is
selected, retained output returns, and input still reaches that shell.
Configure an explicit terminal profile with distinct output and select
it by its advertised label. Run a configured workspace script, open its
output after switching away, and Stop it through the script control.
Verify the script's terminal ID and lifecycle separately through the
daemon.

In the mounted desktop, focus one of two real terminal tabs and use the
native previous and next chords, including a move past each end of the
strip. Confirm that the other platform's chords leave its selection
alone. After each switch verify the selected tab's terminal ID and an
output marker unique to its shell.
