# ADR 0146. Use a feature-selected GPUI shell for Vessel 1

## Context

Vessel 1 already runs its own TypeScript daemon and exposes the Paseo
WebSocket protocol. The native workspace already has a GPUI application and
design kit. The existing native desktop is coupled to a Rust node book,
node identities and node-specific dispatch. The packaged Electron desktop
owns the default Vessel 1 launch.

## Decision

The `paseo-desktop` feature selects the alternate startup of `vessel-app`.
The GPUI app reuses the native kit for assets, window chrome, fonts,
appearance and layout. Domain pages can reuse existing view models and
kit controls. A separate Link namespace owns the Paseo wire and connection.
The selected entry point constructs the Paseo client. Timeouts and reconnect
run on a process-owned Tokio runtime. GPUI receives changes through a watch
receiver and applies them on its own executor.

The shell keeps a managing client and the selected host's independently
authenticated client. The host list comes from the manager, and selecting a
registered host opens a route through that manager. Each mounted host scope
has a new selection entity and retained page entities. An authenticated
reconnect preserves these entities; a host change creates an independent
scope. The transport verifies identity and generation. The domain pages
own resubscription and request semantics.

## Alternatives and trade-offs

Translating every Paseo call into a Rust node command would retain more of
the existing shell. The two protocols use different host routing, workspace
identities and subscription models. A translation through those commands
would blur which server a domain operation targets. A second independent
desktop stack would duplicate GPUI controls, platform behavior and a
separate release input. The feature-selected root keeps the runtime and
transport boundary explicit while sharing the window and controls.
It requires a separate set of domain mounts and coordinated verification
before the feature is ready for general rollout.

## Execution and verification

Run the feature build against an isolated Vessel 1 daemon. The default
address is loopback port 7767. The default daemon directory is
`~/.vessel-app`. Override them with `VESSEL_GPUI_PORT` and
`VESSEL_APP_HOME`. Direct deployment requires an explicitly trusted
server identity, plus TLS for nonloopback. See the native workspace README
for launch and verification details. Ship the feature build as a separate
desktop artifact while Electron remains the default.
