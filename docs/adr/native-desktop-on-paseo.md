# Use the Vessel 1.0 daemon from the GPUI desktop

Decided 2026-12-02. The distributed Electron client remains the default during the GPUI rollout.

## Decision

Ship a separate GPUI desktop executable built from the native workspace with the `paseo-desktop` feature. Its link layer speaks the protocol of the TypeScript Vessel 1.0 daemon. The protocol and client references for the first batch are `packages/protocol` and `packages/client` in the Vessel fork at `7d74ecb74dc4502b90ad11a9c3a97d4ab9db2302`. Local connections use the daemon's configured endpoint, initially loopback port 7767.

The existing GPUI app already separates rendering and input from network I/O. Reusing its widgets, editor and rendering library keeps the native experience without requiring users to migrate their agents, workspaces or daemon. Translating all calls through a Rust node would introduce a second authority for session identity, permissions and queued writes. Running the TypeScript client in a local sidecar would add another process and a second request protocol to ship on all three desktop targets.

## Message and ownership boundaries

The GPUI shell owns the selected host and workspace. Domain views translate user actions into the selected host's Paseo messages and translate replies into view state. A shared Tokio transport handles the WebSocket handshake, request correlation, binary frames, subscriptions and connection generation. The UI consumes changes on the GPUI executor. The daemon owns IDs, persistence, authentication and authorization. Typed domain adapters retain opaque IDs, and report missing capabilities or refusals through the initiating view.

On reconnection, readers resubscribe or request a fresh snapshot. A write whose result is uncertain must retain its original host, object and request identity. Switching selection must not redirect a delayed write or apply a stale reply to the new view. Credentials and terminal contents do not belong in gate logs.

## Acceptance and rollout

The combined gate uses the privately integrated native commit and the pinned Vessel 1.0 daemon in an isolated state directory. Verify native user actions against observable daemon state, and use a synthetic provider for turns that exercise Send. Count a flow only when the integrated run demonstrates its visible result. Record OS package build, installation and launch independently on each platform tested.

The initial flow report covers connection, host selection, projects, workspaces, agent selection, timeline, Send, terminal, files, Changes, settings, providers/profiles, schedules, notifications, usage, plugins and packaged launch. This list measures initial integration. Changing the default also requires reviewing Electron-specific behavior in the fork's `packages/desktop/src`, including startup and quit, opening projects and agent links, windows and menus, OS notifications, external editor actions, browser surfaces and updates. Record platform gaps explicitly before making a cutover decision.
