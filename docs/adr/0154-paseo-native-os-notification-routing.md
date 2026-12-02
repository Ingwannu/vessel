# ADR 0154 — Paseo desktop system notification routing

## Context and decision

The passive feed in [ADR 0134](0134-paseo-native-notices-usage.md) keeps
viewable activity on the authenticated host. Electron separately uses
the daemon's election, application-local notification preferences, native
notifications, and an exact navigation request on click. The GPUI desktop
now uses the same election and permission boundary.

The link projects owned notice events and the daemon's delivery flag.
It partitions its subscriptions into eligible and passive categories, sends
the source's client heartbeat and releases subscriptions on setting changes
or host retirement. Heartbeats repeat the last observed activity timestamp.
A preference and focus check runs on the app thread before posting even if
an earlier eligibility decision is still in flight.

App preferences use the private GPUI settings writer. System delivery,
permission, error, terminal input, plugins and sound default on.
Agent and terminal completion default off. The master opt-out releases
delivery eligibility, leaves in-app activity available and dismisses
owned banners. Plugin mute keys identify exact plugin IDs. Sound uses
the existing Vessel playback backend on Linux and Windows.

## Platform boundary

Reuse the locked GPUI notification bridge on all supported platforms.
Linux uses freedesktop D-Bus and escapes markup in the notification body.
Windows uses the distinct `Vessel.Gpui` identity and the pinned toast
adapter's in-process activation callback. The macOS registry adapter uses
UNUserNotificationCenter in a bundled application with notification
permission. macOS app-provided sound is pending an output implementation.

Every system notice receives an opaque process-local tag. Its activation
consumes the matching entry once. Only built-in agent attention and a
plugin's validated agent target carry an exact agent route. The tag maps to
the authenticated host and that agent. The existing desktop entry inbox
resolves their identity and placement through the manager and arbitrates
navigation against replacement requests. Terminal and other plugin targets
can display banners. Their activation routing is not implemented here.

Using URI conversion would add a parser and allow OS action strings to
influence destination selection. Using per-platform notification libraries
would duplicate the notification stack and package identity. An in-memory
tag limits activation to the running process and bounded receipt lifetime.
Unknown, expired and duplicate tags are ignored.

## Evidence and verification

Source references are Electron's notification handlers, client activity
tracker, notification preferences, and open router at the pinned Vessel 1
daemon revision. Locked GPUI sources are `gpui-pre-linux` and
`gpui-pre-windows` at the native workspace's Zed revision, and registry
`gpui-pre-macos` 0.3.10. GPUI reports neither delivery nor OS permission
status to its caller. Confirm platform permission refusal, delivery and
activation separately in the writer's runtime gate. The notice settings
test button posts only to the local OS with no activation route.

An isolated Linux D-Bus fixture must accept delivery and return a real
default action. Windows needs an installed build, a live toast and its
default action under a disposable user. macOS needs a bundled build and
the OS permission dialog, with a separate denial and approval trial.
On each platform check host collision (same agent ID), held stale request,
unknown tag, global opt-out, one plugin mute and stale window focus. Keep
Electron's installed identity and profile separate in each fixture.
