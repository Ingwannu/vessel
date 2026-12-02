# ADR 0128: Speak the Vessel 1.0 daemon protocol in the native link

## Context

The GPUI workspace has an app for mounting screens, a toolkit and view models
for rendering, and a link that owns network I/O. Vessel 1.0 runs the TypeScript
Paseo 0.18.1 fork. Its client and protocol at `7d74ecb74` describe a WebSocket
session on port 7767. The earlier Rust node's framed RPC and identities cannot
be used for that daemon. The Electron desktop remains the shipped default.

## Decision

Keep a native-only `paseo::transport` in the link and run one Tokio socket actor
per authenticated client. Reuse the native workspace's tungstenite stack for
WebSocket framing and Rustls with an explicitly selected ring provider and OS
roots for TLS. Restrict cleartext to numeric loopback and disallow credentials
in endpoint URLs. Local startup uses the daemon's `server-id`, with a local
credential selected only when `paseo.pid` identifies the matching listener.
Authenticate using the protocol's ordinary hello and wait for `status.server_info`
with protocol version 1 and the selected server ID. The initial accepted ID is
pinned across reconnects. Credential-bearing wire logging in tungstenite is
compiled out via the native `log` feature ceiling.

Use a stable client ID and fresh connection generations. The client can follow
the daemon as it restarts while the generation protects socket-owned state such
as terminal slots and subscriptions. Domain code re-establishes its desired
subscriptions and decides how to reconcile an ambiguous write. The actor never
replays a write. It marks writes that may have reached the daemon as unknown on
loss, correlates responses by request ID and type, and recognizes `rpc_error`.
The actor limits queued commands by count and bytes, pending RPCs by count, and
published events by frame count with the WebSocket message ceiling. A lagged
receiver establishes a fresh snapshot. A binary frame's terminal/file/plugin
header is preserved. Ordered JSON and binary events let stream owners place an
acknowledgement and the first chunk in the same sequence. Domain modules own
message-specific codecs and stream completion.

Destinations registered in the managing daemon open a logical client with
`hosts.route.open`, a separate hello, destination ID validation, and original
Paseo frames tunneled in the existing route envelopes. Parent disconnection
invalidates those routes and drops their socket state. Each open reserves a
close slot so cancel and release remain possible even if the normal send queue
is full. A child uses its own generation and never forwards credentials.

## Alternatives and consequences

An Electron/Node bridge would reuse the complete TS client but add a process
and a second protocol boundary to every native install. The Rust-node client
already owns its own protocol and pairing semantics, so adapting it would
mix incompatible assumptions. Keeping WebSocket and session envelopes in the
native link preserves the shell/view split and uses third-party codecs already
locked. In return, the native domain codecs need to track the pinned TS wire
and may advertise capabilities only after their corresponding consumers exist.
The initial transport advertises owned/explicit events, chunked terminal
replay, and dynamic providers. Physical binary chunking is a separate negotiated
codec and is omitted. Native connection errors expose finite categories and
leave peer-controlled text out of diagnostics.

## Build and verification

The native workspace has its own `spikes/native/Cargo.lock`. Run its aggregated
build and gate from the integrating branch. Use an isolated Vessel 1.0 daemon,
a distinct home and loopback port. A password-enabled fixture verifies that the
native client used the lock-bound local credential. Exercise wrong identity and
wrong password, concurrent replies with both ID placements, refusals, ordered
terminal resize/input/output, two hosts with different IDs, reconnect while an
RPC is pending, and rejection of old-generation writes. Unit fixtures pin the
hello, server info, request ID envelope, and binary route header. Packaging and
platform smoke results belong to the desktop integration gate.
