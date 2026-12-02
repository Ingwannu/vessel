# 0136 — Discover Vessel 1.0 plugins in the GPUI desktop

## Context

The Vessel 1.0 desktop uses the Paseo 0.18.1-based daemon. Its plugin service
has two different inventories. `plugin.list.request` reports configured
installations with their current daemon status and load errors.
`plugin.catalog.get.request` publishes currently loaded plugin IDs, bundle
text, hashes, and requirements. Daemon built-ins can appear only in the
catalog. A server-only plugin publishes an empty bundle. The daemon does
not serialize the individual screens, sidebar items, actions, or other
contributions registered by a React client entrypoint.

## Decision

Extend the shared authenticated Paseo link with typed inventory and logs
reads. Join the two results by the v1 runtime ID. Use the configured status
when both sources report the ID, and treat a catalog-only row as running.
Each source retains its own error, so a failed read still leaves the other
source visible. Pass only client-bundle availability from the catalog decoder
to the native view. A missing bundle field leaves availability unknown.

The shell's Plugins route mounts a GPUI page using the existing kit and
localized plugin strings. Refresh fetches both inventories. Logs opens a
native detail view and requests the selected plugin's retained stdout and
stderr via `plugin.logs.get.request`. Check the echoed installation ID and
current authenticated connection generation before accepting a reply. A new
connection generation refetches the inventory and clears previous details.

## Options and trade-offs

An installed-only view would avoid downloading catalog bundles but omit
built-in plugins and publication metadata. The existing Rust-node plugin
model assumes declarative contributions and uses a different identity
contract. A browser or JavaScript runtime could start to reproduce the
Electron client SDK, but that also requires explicit trust and a compatibility
boundary for the host SDK, rendering, and capabilities. The current route
uses the daemon's wire metadata and existing GPUI controls. The daemon
still transfers client bundle strings when a fresh catalog is requested
because this v1 protocol has no metadata-only mode. GPUI discards those
strings after classification and renders log output as plain text.

This route covers discovery, configured status, live publication metadata,
and logs. Installation, updates, enable/disable, reload, removal, plugin
settings and arbitrary client SDK capabilities are future work here.
React Native/React client surfaces, HTML, and plugin JS execution remain
with the Electron client. Existing daemon-side plugins run on their host,
and the GPUI notifications lane can consume published plugin notifications
through its own subscription. Electron remains the shipped default.

## Verification

The native link regression cases use the v1 response shapes, cover a
catalog-only built-in, conflicting observations during a lifecycle change,
a partial read failure, and ordered stdout/stderr. For the combined gate,
mount Plugins against an isolated v1 daemon with a running local fixture
that emits a startup marker, a disabled installation, and a catalog-only
fixture or shipped built-in. Read the live statuses, open the running
fixture's Logs, verify the marker, refresh and return to the list. Repeat
with a reconnect and check that the app refetches the inventory. Run the
native app through the writer's combined GPUI build and smoke gate.
