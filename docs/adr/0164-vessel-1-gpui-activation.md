# ADR 0164. Bind Vessel 1 desktop activation to the selected host

## Context

The installed GPUI app can open from an ordinary invocation, a workspace
directory, an agent URI, or an OS notification. Linux and Windows can hand a
new invocation to an existing instance. An activation may arrive while the
window or authenticated connection is starting. Manual navigation or a
newer activation may arrive during an asynchronous lookup. The desktop can
also start an installed Vessel 1 daemon explicitly when its local endpoint
is unavailable.

## Decision

Elect the desktop instance before constructing GPUI and retain its inbox in
the root window. A plain reopen activates the existing window and preserves
its host, page, focus and draft. Requests can wait for connection while the local daemon starts. Manual
navigation or a newer activation cancels the pending lookup. Navigation
passes through the same managing
client and authorization as the Hosts page. The resolver returns a typed
selection on one authenticated server. Before moving the window, check its
navigation revision, selected workspace and agent, inbox, and transport
generation. Reuse the existing host's mounted views when the resolved
client is the same connection. A different client gets a fresh page scope.
Notification clicks share this path. A folder received from the OS is scoped
to the configured local daemon because a direct endpoint can resolve the same
path on a different filesystem.

Local startup is a separate, explicit action shown for a selected local
endpoint whose identity or socket is unavailable. The action invokes the
existing Vessel 1 CLI and coalesces repeated clicks while an attempt is
running. The connection's authenticated hello remains the readiness signal.
Closing the window releases the desktop's connection and process election.
The daemon lifecycle remains with its existing supervisor.

The workspace strip mounts once after a host authenticates and stays in its
page scope through reconnects. It shares the selection used by Projects and
the domain pages. Device-local workspace persistence records IDs under the
authenticated server ID. A normal startup may restore a workspace and an
agent after the daemon validates them. A queued desktop activation, manual
navigation, or a new host scope closes the automatic selection for that
scope. The strip can still load its tabs. This gives an explicit navigation
intent priority over a later passive restore without clearing saved tabs.
The app quit hook flushes the latest tab selection before the runtime shuts
down, including when the OS quits the app without closing its window first.

Settings install device preferences before the window's first frame and
observe changes without reconstructing the page entities. Local preferences
stay accessible through Settings while the daemon is disconnected. Browser
and host setup use the same retained page and manager boundaries.

## Alternatives and consequences

A second independent window for every invocation would make a link visible
quickly but discard the association with the existing draft and connection.
An unconditional activation could replace navigation that the user changed
after opening a link. Queuing every link serially would delay the latest
intent behind an earlier lookup. The retained task accepts the newest
navigation while letting a plain reopen preserve the current operation.
A request already delivered to a daemon may still complete after a
superseding action, so its result cannot be used for navigation.

Starting a daemon automatically during every launch would hide local
setup errors and change process ownership. The local button makes the
operation intentional and keeps a remote connection failure separate
from daemon discovery.

Verify this through the installed artifact and an isolated daemon. Include
a cold project open, an exact routed agent URI, a delayed lookup followed
by manual navigation, a warm repeat with an unsent draft, a notification
click, daemon startup after an ordinary offline launch, and offline
Settings persistence. Check each OS handler and actual window activation
on its native platform.
