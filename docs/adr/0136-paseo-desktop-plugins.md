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
Configured installations also expose **Enable** or **Disable**. The action
uses the configured flag because the host-wide switch can keep an enabled
installation stopped. A confirmed, refused, or ambiguous result rereads
the inventory. The client never replays an interrupted lifecycle request.

A running publication with a known runtime ID can expose a compiled native
adapter. The adapter table follows three registrations in the pinned fork.
`host-agents/main` runs the example screen's selected-host agent query and
reports the returned page count. `sidebar-views/workspaces` opens a native
sidebar contribution with project and paged workspace selection using the
existing directory client and shell selection. `local-example/counter`
requires a selected workspace and invokes only that installation's
`increment` method with a typed integer. The reply supplies the count and
handler label. These entrypoints are reachable from the relevant plugin
rows. Closing the route or switching connections invalidates its requests.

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

Installation, updates, reload, removal, plugin settings, and auto-refresh
from external catalog events remain future work. The sidebar adapter covers
the selected host's project and workspace directory, with pin grouping and
other example sidebar views still in Electron. The host-agents adapter
offers the selected host query. Its cross-host shortcuts remain in Electron;
the GPUI shell already provides authenticated host navigation. The counter
uses the typed daemon action and omits its workspace browser control. Arbitrary
HTML, web embeds, React client callbacks, dynamic registrations, generic RPC,
and binary plugin payloads have no GPUI plugin route. Existing daemon-side
plugins run on their host. Electron remains the shipped default.

The three registrations come from `plugin-examples/hosts/index.client.tsx`,
`plugin-examples/sidebar-views/index.client.tsx`, and
`plugin-examples/local-plugin/index.client.tsx` in the pinned fork. A runtime
alias has its own identity and receives no adapter. The daemon's publication
establishes availability under its configured ID; it does not attest the
bundle's source or introduce permissions on the desktop. The native layer
does not read or execute its JavaScript to infer additional capabilities.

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

In an isolated fixture install the three upstream example directories under
their canonical IDs, along with an arbitrary client example such as
`markdown-panel`. Verify that GPUI opens the three native destinations, the
agent count is returned by the selected daemon, a workspace row sets the
real checkout selection, and the counter advances from 0 to 1 using the
plugin's daemon response. Verify that the arbitrary bundle and a renamed
example installation show no native contribution entry. The link includes
regression cases for that allowlist, the exact daemon RPC envelope, and
rejecting unsupported response payloads. Worker builds and test execution
belong to the integration gate.
