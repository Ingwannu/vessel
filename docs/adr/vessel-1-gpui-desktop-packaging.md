# Separate GPUI desktop packages for Vessel 1

Status: private integration source, 2026-12-02.

## Context

Vessel 1 ships Electron with the TypeScript daemon. The GPUI app reuses the
Rust native workspace and establishes its own Paseo-protocol connection to
that daemon. The integration gate needs to test a clean installed launch
alongside Electron. The same workstation may run both desktops and the
test must use a separate daemon state directory.

## Decision

Package the integrated `vessel-app` binary as `vessel-gpui` with a
distinct OS launcher, installation directory and bundle identity. The
launcher runs the executable directly. The shell and link own the daemon
lookup and loopback authorization, with 127.0.0.1:7767 as the default.
Electron continues to ship as the default desktop.

On the build host reuse the existing native release compiler, the pinned GPUI
workspace and fonts, and its MSVC/FXC and icon toolchain. Run its compile
phase with the `paseo-desktop` feature, which selects the Vessel 1 client,
and with the Rust node companions and update key disabled. Stage a
`.deb` and a per-user NSIS installer and ZIP under a separate product name.
Debian's native package owns the menu and icons and resolves linked
libraries against the build host. NSIS creates the user's Start menu
entry and Installed apps registration. The package recipe writes file
checksums and the exact source commit for the receiving gate.

The optional macOS recipe uses the same native binary and assets in a
Finder app bundle on Apple Silicon. An ad-hoc signature lets the writer
validate the bundle structure with no signing identity. The private
workflow assembles and verifies the ZIP on the runner. Upload or broader
distribution requires a separate approval.

### Optional local startup

Electron's desktop manager reads the local daemon state, starts a bundled
supervisor when built-in management is enabled, and retains the exact
locked instance for quit. That quit path honors the keep-running setting
and closes only an instance the desktop owns. The alternate GPUI package
keeps the attach-first behavior and uses the same fork's managed CLI
start when the user requests it. The CLI retains daemon ownership, PID
locking and readiness policy. The GPUI start helper checks the loopback
listener and persisted home configuration first. The transport verifies
the daemon's identity after startup. Closing GPUI disconnects the client.

The approved Electron package already carries a hidden CLI shim and
runtime. Reusing it lets GPUI remain small and avoids introducing a second
daemon installation or lifecycle service. A built Vessel 1 source checkout
with Node.js 24 is the companion option for a machine without Electron.
Discovery uses recorded package locations or an explicitly configured
fork checkout with its Vessel CLI marker. The normal desktop startup
remains usable against an existing daemon without discovering a CLI.

### Agent link ownership

Vessel GPUI advertises `vessel-gpui://` at the operating system boundary.
This allows both applications to install side by side while Electron owns
its existing `vessel-app://` links. Linux and Windows pass the URL directly
to the executable as one argument, and macOS delivers it through Launch
Services. The runtime owns parsing and routing by server and agent ID.
An explicit GPUI command-line invocation accepts the Electron scheme for
existing links. Windows associates the scheme with the per-user
installation and removes the association only while that command is still
registered. The portable Windows ZIP can be launched with a URL manually.

## Trade-offs

Reusing the Electron packaging would tie verification to its bundled
daemon and existing install identity. Extending the Rust native feed
would couple GPUI evaluation to a second release/update channel. The
separate packages let the writer inspect, install and remove GPUI on the
same machine and upgrade it manually. The initial Linux target is Ubuntu
24.04 amd64, Windows is x64, and the macOS recipe targets macOS 15 arm64.
Windows is unsigned. The macOS signature covers local bundle integrity.
Platform distribution trust and an authenticated launch are separate
verification steps.

See the [private packaging guide](../../spikes/release/paseo-desktop/README.md)
for commands and the acceptance gate.
