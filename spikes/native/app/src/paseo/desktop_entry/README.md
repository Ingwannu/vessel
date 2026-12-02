# OS activation for the GPUI Paseo desktop

The separate `paseo-desktop` package installs `vessel-gpui`. Launch it with
an existing absolute directory or `--open-project` followed by that
directory. Agent activation uses
`vessel-gpui://h/<server-id>/agent/<agent-id>`, with each ID percent-encoded
as a path segment. The shell mounts the inbox before the GPUI run loop and
consumes it after creating the root window. The app's inbox and navigation
code reuse the project's typed directory and agent lookup over the
generation-scoped Paseo transport.

## Architecture decision

### Context

Vessel's Electron desktop accepts a directory from the command line and an
agent link from the command line or OS. Its project listener registers a
project on the chosen host. Its agent navigation queues a target until a
window is ready and retains both the server ID and agent ID. The GPUI
desktop is installed alongside Electron while these flows are gated.

### Decision

The OS handler for the GPUI package is `vessel-gpui`. The argv parser also
recognizes the Electron fork's `vessel-app` agent link for explicit invocation.
Both link forms carry the same two opaque IDs. OS URI activation accepts a
single agent route and admits no path imports, option forwarding, or process
execution. The bounded inbox retains the newest valid request while the
shell starts or resolves an earlier request.

The directory flow validates an existing absolute path on the desktop and
uses the authenticated local manager's existing project-add RPC. The path
belongs to that machine, so a selected remote connection cannot receive it.
The manager supplies the project ID and workspace registration is a
separate user action.

An agent link names the authenticated manager itself or a destination that
passes the same verification as the Hosts screen. A destination must be
online and its ID must agree with any reviewed invitation. The desktop
checks the registration before reusing a selected route or asking the
manager to establish one. The destination handshake must match the same ID.
The lookup result supplies the exact project ID, workspace ID and checkout
path. The returned agent ID must equal the link ID because the daemon's
lookup also accepts CLI aliases. After lookup, the shell checks the
connection generation and current navigation before changing the selection
and bringing its window forward.

Notification callbacks resolve their opaque OS tag to the authenticated
host and agent IDs captured when the notice was posted. The callback
holds a clone of `LaunchInbox::notification_sender()` and calls
`open_agent(host, agent)` with those exact values. This queues the same
typed navigation and leaves host and agent resolution to the normal
shell path. The sender can only queue agent navigation.

### Alternatives and consequences

Registering the original scheme would make ordinary Electron links depend on
which desktop last took OS ownership. A separate scheme leaves the existing
Electron handler and CLI discovery intact. Using a directory-open RPC for
project launch would provision a workspace sooner than the Electron flow.

GPUI supplies LaunchServices URL callbacks on macOS. The agent link
requires an agent with a workspace and registered project placement.

### Linux and Windows instance ownership

The app claims GPUI instance ownership before constructing the UI. A
kernel file lock identifies the current owner, and a separate startup lock
keeps publication and forwarding ordered during simultaneous launch.
Ownership belongs to the installed executable path, the graphical session
and any explicit `VESSEL_APP_HOME` override, within the current user's
runtime directory or profile. The same launch profile can recover after a
crash because the kernel releases the owner lock. Relaunch with no args
requests focus over a separate signal, preserving pending navigation.

Linux uses a Unix socket in an owner-only runtime directory. Both endpoints
check the kernel's peer UID. Windows uses a local named pipe and a fresh
private rendezvous in the Windows LocalAppData known folder. It relies on
the inherited user-profile ACL, rejects reparse points in the rendezvous,
and proves possession of the same per-start key in both directions before
sending argv. The service rejects remote pipes and the client uses Tokio's
identification-only impersonation level. The transport is bounded,
revalidates with the original argv parser, and acknowledges enqueue in the
existing process. The shell applies the authenticated route and requests
activation through GPUI when the window is inactive.

We reused the standard library's cross-platform locks, Rustix's safe Linux
filesystem and credential APIs, Tokio's local transports and the already
locked RustCrypto MAC. A global port, predictable global pipe and PID
file were rejected because they can collide across login sessions or leave a
stale process identity after a crash. A missing safe rendezvous allows an
ordinary cold launch. A contended owner with a failed handoff receives a
diagnostic and never opens a secondary window. Foreground activation still
depends on Windows and compositor policy. The pinned Wayland backend can
request activation but exposes no API to apply another process's compositor
token to the existing surface.

Verification uses the packaged desktop and isolated Paseo daemons in the
integrated native gate. Exercise project registration, exact local and
registered-host identity, macOS activation before and after root creation,
stale replies after a deliberate navigation, and unsupported URI shapes.
