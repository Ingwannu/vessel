# Vessel 1 GPUI desktop packages

The private build packages the integrated native workspace for a separate
install. The installed entrypoint is `vessel-gpui` (`vessel-gpui.exe` on
Windows). Open **Vessel GPUI**. The desktop first tries the local
Vessel 1 daemon at `127.0.0.1:7767` and its
`~/.vessel-app` state directory. `VESSEL_APP_HOME` can point the desktop
at a disposable daemon home for validation. Electron remains the
default desktop.

## Local daemon on a fresh machine

GPUI connects to an existing Vessel 1 daemon first. The daemon is a
separate prerequisite on a fresh machine. Install a matching Vessel 1
desktop package, which carries the TypeScript daemon and its CLI, or use a
built checkout of the Vessel 1 fork with Node.js 24. An installed Electron
bundle provides the CLI without a separate Node.js installation. GPUI
offers **Start Vessel 1 daemon** after a failed local connection. Click it
to invoke the installed CLI for the same daemon home. Closing GPUI leaves
the daemon available to other clients.

### Use an installed Vessel 1 desktop

On Ubuntu, use the matching Vessel 1 Electron `.deb` installed at
`/opt/Vessel`. On Windows, use the matching per-user Electron setup in
`%LOCALAPPDATA%\Programs\Vessel`. On macOS, install the matching
Electron `Vessel.app` in `/Applications` or `~/Applications`. These
locations provide the shipped `resources/bin/vessel-app` or
`resources/bin/vessel-app.cmd` shim (inside `Contents/Resources/bin`
on macOS). Open GPUI and use its Start action. With an AppImage or a
custom installation directory, start Vessel 1 from its own app, then open
GPUI to attach.

### Use the Vessel 1 TypeScript fork directly

Follow the approved Vessel 1 fork source, which this integration tracks
at `7d74ecb74dc4502b90ad11a9c3a97d4ab9db2302`. Install Node.js 24 and npm
and build the daemon/CLI from that checkout. Native npm dependencies
may require the platform compiler tools if no matching prebuild is
available. From the fork root, run

```sh
npm ci
npm run build:server
```

For a GPUI-controlled Start action, launch GPUI with the absolute checkout
path as `VESSEL_GPUI_VESSEL1_ROOT`. It looks for Node.js 24 on the desktop
process's absolute PATH entries. Set `VESSEL_GPUI_NODE` to the absolute
Node executable path when the GUI has a different PATH than the terminal.
The upstream Paseo npm CLI uses the same package name and a different
product identity. Use the Vessel 1 fork's built CLI here.

To start manually from the built checkout, run

```sh
node packages/cli/dist/index.js daemon start --timeout 30
```

The CLI and GPUI both honor `VESSEL_APP_HOME`. For a custom GPUI port,
configure `daemon.listen` in that daemon home's persisted settings through
the Vessel 1 CLI and set `VESSEL_GPUI_PORT` to the same port. The GPUI
Start action admits an exact `127.0.0.1:<port>` listener for that home.
Existing listeners still go through the normal authenticated connection.

## Build host build and outputs

The writer submits `spikes/release/paseo-desktop/build-job.sh` for the
integrated native commit using the admitted Build host driver. The driver runs
as the build account, supplies `ARTIFACTS` and `OUT`, and provides the Rust
target/cache directories. The job defaults to label `1.0.0`. To select
another label or existing tool directory, set the variables in the
writer's job script before invoking `build-job.sh`.

The job builds both targets by default. To produce the Debian artifact
independently of the Windows toolchain, set
`VESSEL_GPUI_TARGETS=linux-x64` when invoking `build-job.sh` or `build.sh`.
The Linux-only set contains the same `.deb`, `build.txt` and
`SHA256SUMS` in the usual output directory. An explicit `both` selects the
default set.

Both modes need the libraries for
[the native Linux build](../../native/README.md#build-run-gate),
Node/npm, the pinned Rust toolchain, dpkg-dev, binutils and resvg. The
dual-target mode adds clang/LLVM with unversioned `llvm-rc` and
`llvm-readobj`, lld, NSIS, Wine, zip, ImageMagick 6, and msitools for
first-time shader compiler provisioning. The default job references Build host's existing
`$HOME/cache/vessel-release-1.98.1` tools and SDK cache and creates a
job-local Wine prefix. An override `VESSEL_TOOLS_DIR` contains `bin/cargo-xwin`, `bin/resvg` and
`fxc/{fxc.exe,d3dcompiler_47.dll}`. The compiler also uses this directory
for its Xwin SDK cache and Wine prefix. Existing tools can be reused.
When the writer needs first-time setup, run the following in the same
admitted job before packaging.

```bash
export VESSEL_TOOLS_DIR="$HOME/vessel-release-tools"
spikes/release/paseo-desktop/prepare-tools.sh
spikes/release/paseo-desktop/build-job.sh
```

The job selects the native Cargo feature `paseo-desktop` through the
existing release compiler's compile-only path, assembles the package set and verifies
`SHA256SUMS`. `$ARTIFACTS/vessel-gpui/` has the Ubuntu 24.04 amd64 `.deb`,
Windows x64 setup EXE and portable ZIP, `build.txt`, and `SHA256SUMS`.
`$OUT` receives only the text receipt and checksums from this script.

The Windows release compiler checks the executable's PE imports against
its Windows 10/11 system DLL list. The per-user desktop activation code
uses `sysinfo` to scope the IPC rendezvous to the current Windows session.
Its linked `pdh.dll`, `powrprof.dll`, and `psapi.dll` are supplied by Windows
and need no bundled copies. Microsoft documents their exports in
[PdhCloseQuery](https://learn.microsoft.com/en-us/windows/win32/api/pdh/nf-pdh-pdhclosequery),
[CallNtPowerInformation](https://learn.microsoft.com/en-us/windows/win32/api/powerbase/nf-powerbase-callntpowerinformation),
and [GetModuleFileNameExW](https://learn.microsoft.com/en-us/windows/win32/api/psapi/nf-psapi-getmodulefilenameexw).

Both Linux package variants require `fonts-dejavu-core` or `fonts-noto-core`.
GPUI and its component library resolve `.SystemUIFont` during startup, before
Vessel applies the bundled Geist and Pretendard theme. The pinned GPUI can
resolve either package's sans face from its fallback list. The dependency lets
APT supply that face on minimal desktops with the stock font configuration.
ELF dependency scanning only detects linked libraries, so the archive declares
this startup requirement in its Debian control template.

## macOS recipe

Vessel enables the GPUI platform's `font-kit` feature for macOS. The pinned
macOS backend uses it to select `AppleTextSystem` and rasterize text. Without
it, an app can connect to the daemon and build project rows while rendering
no glyphs. The packaging script checks the resolved backend feature, and the
hosted fixture verifies the visible project and the native pointer click.

On Apple Silicon macOS 15 with Xcode, Node/npm, Rust, resvg and
ImageMagick, run `spikes/release/paseo-desktop/build-macos.sh 1.0.0 NEW_DIR`
from a clean integrated checkout. The ZIP expands to `Vessel GPUI.app`,
which can be moved to Applications. The separate manual GitHub Actions
workflow uses the same script and keeps its output in the runner's
temporary directory. The private bundle is ad-hoc signed. Gatekeeper
policy for a downloaded copy requires separate distribution validation.

## GitHub-hosted desktop checks

The [hosted desktop check](native-gate/README.md) builds and exercises
the installed Windows and macOS packages against a pinned local daemon.

## Agent links

Open `vessel-gpui://h/<serverId>/agent/<agentId>` to navigate in the GPUI
desktop. Linux advertises `x-scheme-handler/vessel-gpui` and forwards a
single URL via `%u`. The Windows setup registers a per-user handler that
passes the URL to `vessel-gpui.exe`. Use explicit command-line invocation
with the Windows portable ZIP. On macOS, Launch Services dispatches URLs to
the installed GPUI bundle's open-URL handler.

Electron's OS scheme is `vessel-app://`. An explicit GPUI invocation can
accept that scheme when opening an existing link from a terminal.

## Writer's acceptance check

1. Record the integrated commit and Build host job receipt, then verify the
   artifact checksums in `$ARTIFACTS/vessel-gpui`.
2. On Ubuntu 24.04 amd64 install the `.deb` with
   `sudo apt install ./vessel-gpui_1.0.0_amd64.deb` in a disposable graphical
   environment. Check `/usr/bin/vessel-gpui`, the menu item and icon.
   As the desktop user, launch from the menu.
3. On a disposable Windows x64 machine, run the setup as an ordinary
   user. Verify **Vessel GPUI** in the Start menu and Installed apps and
   launch it. Launch the extracted ZIP separately. Uninstall the setup
   and verify the installer removes its own shortcut and registry entry.
4. Use an isolated Vessel 1 daemon on port 7767 for both desktop runs,
   with its test home accessible to the desktop user. Launch without
   an endpoint override or command-line arguments. Confirm that the
   installed launcher reaches the test daemon's authenticated identity
   and exposes its registered project. Record Linux and Windows evidence
   separately. Running a binary under Wine is a preliminary Windows check.
5. If the macOS workflow runs, verify bundle identity and signature,
   open the app as the desktop user and repeat the same daemon check on
   Apple Silicon. Keep macOS evidence separate.

### Daemon startup and quit

Use disposable user state and a matching TS daemon on each platform.

1. With a healthy isolated daemon on port 7767, launch the ordinary
   package shortcut. It should authenticate even when no compatible
   launcher can be discovered. The daemon PID and server ID stay constant
   across GPUI quit and reopen.
2. With a fresh home and no daemon, launch that shortcut with the matching
   Vessel 1 desktop installed in its default location. GPUI should offer
   Start. Verify there is no startup before the action, then click Start
   and wait for authenticated Projects. Record actual PID, expected
   server ID and home. Repeat with a built TS checkout and Node.js 24
   instead of the Electron bundle.
3. Close GPUI after startup. Verify the same supervisor and session state
   stay available, including an existing terminal if the fixture has one.
4. Exercise a missing CLI, wrong Node version, occupied loopback port,
   a home with a different listener, and a manual/racing start by another
   client. The GPUI must preserve the existing listener and use the
   normal handshake to establish identity. Verify the installed Electron
   daemon/start/quit path separately.

### OS link delivery

Verify both cold and warm link delivery on each platform against the same
isolated daemon and fixture agent. Compare the selected agent with the link
target. Also verify that Electron remains the handler for its own scheme
when both apps are installed.

- Linux: inspect the GPUI desktop entry and open the fixture link through
  the desktop's URL opener. If the desktop asks for a handler, select
  Vessel GPUI in the disposable user's session.
- Windows: inspect the default command under
  `HKCU\Software\Classes\vessel-gpui\shell\open\command`. Use the
  Windows URL opener after installing as an ordinary user. Verify the
  GPUI-owned registration is removed on uninstall and a reassigned
  handler survives uninstall in a separate run.
- macOS: inspect `CFBundleURLTypes` in the installed bundle and pass the
  fixture link to `open` from the desktop session.

The installed Linux fixture has exercised cold and warm links, including return
to the same window with the original unsent draft. The hosted suite records
Windows and macOS results separately for each published source revision.

The build and installer carry the source license and the notices for the
embedded fonts and GPUI. See the
[packaging decision](../../../docs/adr/vessel-1-gpui-desktop-packaging.md).

## Optional Linux WebView

To build the Debian package with the managed GTK window, set
`VESSEL_GPUI_TARGETS=linux-x64` and `VESSEL_GPUI_LINUX_WEBVIEW=1` when
running `build.sh`. The build requires GTK 3.24 and WebKitGTK 4.1 version
2.42 or newer, including their development headers. The separate helper
runs under the desktop user's account. The package owns the helper and
includes a path-specific AppArmor profile so WebKit can create its renderer
sandbox on Ubuntu. The build receipt records both library versions and the
helper digest. See [WebView implementation and verification](../paseo-webview/README.md).

## Desktop notifications

Linux uses the desktop session's freedesktop notification service. The
Windows package uses the app identity `Vessel.Gpui`; macOS requests
notification permission for the installed application bundle. Delivery and
click activation need a platform-specific test with the matching session
and notification service. See [notification routing](../../../docs/adr/0154-paseo-native-os-notification-routing.md).
