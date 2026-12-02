# Hosted Vessel GPUI desktop check

Push to a `gpui/**` branch to run **GPUI hosted desktop** on GitHub's
`windows-latest` and `macos-latest` images. The triggering commit is the
desktop source. The second checkout uses the exact Vessel 1 daemon source
specified in the workflow. Each job builds its daemon and its packaged
desktop for that OS. The build step records the checksum manifest digest
as a job output, which the installed fixture checks before running the
packages. Packages stay on the runner.

The Windows recipe uses the runner's MSVC and Windows SDK, compiles the
icon rasterizer from source, and verifies the vendor SHA-256 before running
the pinned portable NSIS compiler. It accepts the same vendor ZIP from
either mirror or from the checksum-verified Chocolatey package payload.
The vendor compiler's Unicode x86 installer stub runs on the x64 runner
and uses the 64-bit registry view for the x64 GPUI executable. The macOS recipe packages the Apple
Silicon app and verifies its bundle signature before installing it in
the current user's Applications folder. The package recipes keep the
existing Vessel Electron product and handler separate from Vessel GPUI.

The fixture starts a loopback-only daemon in a fresh application home. It
generates a disposable password, proves that an unauthenticated client is
refused, then seeds and reads back a project with the pinned SDK. It uses
a project display name distinct from the path, so OCR cannot direct a
click to the path beneath the project control. The installed desktop
must show that project from the pinned daemon. Native pointer input clicks
the on-screen project and the same window must display the fixture
workspace. Windows also opens the portable ZIP's application. Removal
must clear the fixture package and its installer-owned registrations.
The fixture checks the workspace marker is absent before clicking.
It attempts package removal even if window cleanup fails and also
verifies the daemon no longer listens on its local port.

Windows requires a native x64 desktop and an unelevated direct launch.
The launcher checks one installed Python 3.11+ executable and skips the
WindowsApps alias. On an elevated hosted login it attempts Windows' Basic
User restriction in the same login. The direct fixture verifies that the
Start menu shortcut targets the installed executable, checks its bytes
against the manifest-checked ZIP, then starts that exact executable as a
child to inherit the restricted token. The foreground PID must match the
child. Both the installed and portable app tokens must be unelevated.
The separate Start menu test launches the actual shortcut through Windows
Shell and records the token assigned by that shell. It gives the shell a
fresh install and daemon and reports its own GUI and cleanup witnesses.
On a hosted administrator login, the Start menu test runs first so a
restricted fixture cannot block the administrator click diagnostic. Both
routes use the same process token query for the fixture and app and report
elevation and enabled Administrators membership separately. Windows cleanup
verifies the isolated endpoint can be bound and listened to exclusively.
A connection timeout alone leaves listener release unverified. A route that
encounters an existing installation or home records the failed preflight.
The two source-bound receipts distinguish the direct standard-user gate
from any elevated shell run. The test accepts the hosted Windows Server
desktop as evidence for that image.
Windows OCR must be available in English. The capture and OCR helpers run
without console windows. OCR sends UTF-8 bytes directly to Python, and the
driver checks the app's foreground window before capture, before OCR and
after OCR. A bounded helper failure gets one fresh sample. The macOS fixture
requires a logged-in GUI session with screen capture and native pointer input
available. Missing capability fails the affected witness and the job.
Install and foreground launch are recorded independently of GUI capture.
The summary exposes the two macOS capability checks separately.
If a project label is missing, the summary distinguishes a missing native
window, unstable capture, unreadable text, and recognized connection
states. The pinned daemon's existing info-level events report accepted
loopback hellos during app exercise and whether its project-list count
exceeds the seed SDK's single read. The fixture excludes both seed SDK
identities. These diagnostics do not substitute for the project and
click witnesses. macOS window capture excludes the shadow because it
would offset the click when mapping screenshot pixels to screen points.
If macOS OCR returns no text, the fixture renders a known AppKit window
in the same desktop login and runs the same capture and Vision path. The
summary includes fixed default Metal device properties, pixel and point
dimensions, scale, a sampled color count and luminance range. This helps
locate failures in rendering, window capture or OCR without sharing a
frame. The reference uses no app or daemon data and runs after the GPUI
fixture cleanup. Launch Services starts its signed fixture bundle. The
diagnostic records the reference process, owned window, foreground status
and capture independently. This preserves window evidence when another app
holds focus. A visible reference does not credit any GPUI action.

When both GPUI captures miss the project and cleanup succeeds, the same
AppKit reference also clears a native CAMetalLayer drawable red, blue,
then red and submits each drawable to Metal. The reference and GPUI
capture must use the same display. The driver checks three interior
points in two consecutive foreground region captures per color. The
summary reports successful GPU completion, a drawable callback with a
positive presentation time, and actual stable captured colors separately.
This locates the gap beyond AppKit or within GPUI without changing any
GPUI click or URI result.
The reference owns its AppKit view and backing layer on the main actor.
The hosted job compiles the visual helper before building the Rust bundle.

The hosted macOS fixture can compare a window-only image with the same
foreground window's rectangle on the main display after a stable window
fails to show the project. Each capture checks the exact executable, PID,
window ID and rectangle before and after. The screen rectangle must fit
the display and produce the expected pixel dimensions. If Vision reads
the synthetic project in the screen region, an actual native click still
requires the project before input and the newly visible workspace in the
same window after input. The summary emits bounded pixel and marker
observations. The captured images and OCR text stay on the runner.

If the two stable macOS captures both lack the project, the fixture first
saves the ordinary failure and verifies cleanup. It then uses the same
checked bundle in a new process and fresh isolated daemon to measure the
app's CPU scene and frame callbacks. The diagnostic reads protected stderr
and supplies seven fixed frame booleans in a separate report. It also
records the renderer bridge readiness flag and allowlisted error categories.
The ordinary visual and pointer witnesses determine the job result.

On that failure path, once both ordinary processes and their fixtures have
cleaned up, the macOS job can build a separate Metal diagnostic bundle from
the cached, SHA-pinned Apple renderer and the pinned overlay. Admission
checks the new manifest, app source and build label, ordinary manifest,
and both overlay inputs before the fixture launches a fresh process. Its
receipt binds those values to the ordinary receipt digest and retains the
fixed initial and project renderer stages. The job keeps the ordinary
package and receipt as the source of its click and URI verdicts.

The URI-enabled preview runs the full suite through macOS Launch Services
and the Windows Start menu. After the project click, each OS opens a cold
agent link and a second link with the app already running. The second
agent must appear in the original process and window. Windows also checks
that reopening the app restores that window. The receipt records warm URI
and reopen success only after matching the original PID and window handle.
The separate Windows direct and portable tests keep their ordinary launch
checks because the OS handles URI activation outside the directly
launched executable.

The job summary contains fixed witness names and checked source and
package hashes. Screenshots, synthetic credentials, packages and raw
daemon logs stay in ephemeral runner storage. The workflow has read-only
repository permissions.
