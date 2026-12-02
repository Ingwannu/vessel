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

An agent link names a server in the authenticated manager's directory or
the manager itself. The desktop reuses the selected route when it matches,
or asks the manager for a route whose handshake must match the same ID.
The lookup result supplies the exact project ID, workspace ID and checkout
path. The returned agent ID must equal the link ID because the daemon's
lookup also accepts CLI aliases. After lookup, the shell checks the
connection generation and current navigation before changing the selection
and bringing its window forward.

### Alternatives and consequences

Registering the original scheme would make ordinary Electron links depend on
which desktop last took OS ownership. A separate scheme leaves the existing
Electron handler and CLI discovery intact. Using a directory-open RPC for
project launch would provision a workspace sooner than the Electron flow.

GPUI supplies LaunchServices URL callbacks on macOS. Linux and Windows
deliver the launch request in argv. Reusing an already-running Linux or
Windows process would require a dedicated user/session-scoped forwarding
transport and window ownership protocol. The first slice starts a new
process on those platforms. It also requires an agent with a workspace and
registered project placement.

Verification uses the packaged desktop and isolated Paseo daemons in the
integrated native gate. Exercise project registration, exact local and
registered-host identity, macOS activation before and after root creation,
stale replies after a deliberate navigation, and unsupported URI shapes.
