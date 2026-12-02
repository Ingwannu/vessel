# ADR 0134 — Authenticated Paseo notifications and Usage

## Context

Vessel 1.0 has a Paseo 0.18.1 daemon and a GPUI desktop in integration. The
existing Rust node has its own quota accounting and notice election models.
Paseo publishes live attention events and independently streams reports from
provider and plugin sources. A request can fail after streaming some reports.
Configuration and report labels can change between reads.

## Decision

The native link's Paseo notices module adapts the owned notification event
feed and Usage report RPCs at the edge of the existing authenticated
WebSocket transport. Serde decodes only fields needed by the views. The
connection generation fences both reads and subscriptions. The GPUI shell
mounts one Notifications entity and one Usage entity per selected host.
They share the existing kit and localized view catalogs.

Notifications use a passive subscription for agent attention, terminal
attention and advertised plugin notifications. This view retains a bounded
in-memory list. It rejoins on reconnect and releases its owned subscription
on retirement. The daemon does not replay these events. The view can flag
a gap without competing with the daemon's desktop-push recipients.

Usage waits until the page opens, checks the advertised host switch, and
streams the host's account reports. Refresh sends the provider bypass flag
only on an explicit click, for either the current opaque report ID or all
reports. The view uses provisional updates during the read and only drops
missing accounts after a successful completion. A reconnect reads the new
generation's values and preserves the selected ID if it is still present.

## Alternatives and effects

The existing Rust node commands would require fabricating node profile
bindings and consent or accounting facts the daemon never sent. Reusing
the kit's controls and quota presentation preserves visual consistency
while keeping the two protocols separate. The Usage stream takes slightly
more state than a single response because reports have useful independent
results. Bounded delivery makes overflow or disconnect visible as a failed
read and preserves the last completed inventory.

OS delivery and deep-link activation are separate from the passive activity
view. Older hosts which provide only the legacy provider-list RPC cannot
offer this refresh contract.

## Verification

In the writer's integrated native build, run against the pinned isolated
daemon. Publish an agent, terminal or plugin event after Notifications
subscribes, verify it is received while the tab is hidden, and repeat after
reconnect. Seed two account reports with distinct labels, select the second,
refresh that report and the full host list, then reconnect to the same host.
Verify the selected ID survives and that failure cannot remove inventory.
Switch hosts and verify that data and events follow the newly authenticated
client. Confirm usage-off, missing capability and denied reads display their
own state without falling back to the Rust node.
