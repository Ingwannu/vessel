# Vessel 1.0 GPUI host settings

The private native app's Settings page gets its authenticated `PaseoClient`
from the shell. The shell owns host selection and the Settings route. The
app's Settings entity owns the active generation, the draft, and display state.
The link crate decodes the daemon's Settings and catalog responses and
constructs typed changes at the RPC boundary. The Vessel 1.0 TypeScript daemon
owns permission checks, provider probing, persistence, and effective settings.
The device's own preferences and project configuration have separate owners.

## Decision

The TypeScript fork at `7d74ecb74` handles
`get_daemon_config_request`, `set_daemon_config_request`, and the provider
catalog operations in server session dispatch. A file or CLI editor would
need direct filesystem access to each selected host and would bypass those
application permission checks. The native app reuses the shell's routed
session and GPUI kit, with serde projections for the daemon responses.
The settings read requires `daemon.read`. The catalog can also be read with
`hub.execute`. Writes require `daemon.manage`.

A save sends a narrow patch and waits for a response confirming the requested
value. An active provider override in the response takes precedence over a
cached probe. Profile edits face a different constraint because the wire
operation replaces the entire profile list. The page allows one operation in
flight, rereads immediately before writing, rejects a missing or renamed
target, and carries the other records and extension fields through using
`RawJson`. The protocol has no conditional write, so other clients can still
write between the read and patch. Reconnect fences both calls to the same
authenticated generation and never replays a save.

This slice exposes daemon switches for MCP injection, archive after merge,
terminal hooks, idle runtime cleanup, and launch recovery. Provider rows
show host availability and advertised models/modes, and support toggling
provider enablement. Refresh rereads host settings and the cached catalog.
Recheck providers asks the daemon to run its probes again. Profile rows show the host's launch bundles and support
renaming an existing profile. A Settings selection opens that record's
details. The composer may use the link's catalog and profile APIs for its
own launch choices. Creating, removing or editing the launch parameters of a
profile requires additional UI. Advanced provider, project, and device-local
configuration are outside this page.

## Integration verification

Run the private integrated GPUI desktop against an isolated Vessel 1.0 daemon.
Select Settings, switch a daemon setting, reload, and observe the persisted
value. Open a provider, change enablement, and confirm it survives a reload.
Rename one profile with options and other profiles present, then inspect
both the renamed profile and the retained fields. Switch between two hosts
with the same profile IDs and check that only the selected host changes.
Use a read-only principal and a disconnected routed host to verify refusals,
disabled controls upon disconnect, and fresh loads on reconnect. The writer
owns the build and runtime gate. Electron remains the default desktop.
