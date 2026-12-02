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

Windows requires the native x64 desktop and an unelevated fixture token.
The launcher checks one installed Python 3.11+ executable and skips the
WindowsApps alias before dispatching either token path.
On an elevated hosted login, the launcher attempts Windows' Basic User
restriction in the same login. The fixture independently checks the
launcher's privilege and the installed application's token. A successful
exit must have the corresponding source-bound fixture receipt. If the
restricted attempt cannot provide a receipt, an elevated diagnostic may
report the witnessed lifecycle and tokens separately. That run fails the
standard-user requirement and the job. The test
accepts the hosted Windows Server desktop as evidence for that image.
Windows OCR must be available in English. The macOS fixture requires
a logged-in GUI session with screen capture and native pointer input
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

The ordinary suite is the gate for the first packaged GPUI preview.
Cold and warm URI activation need a later package with the desktop URI
runtime. The driver has a full mode for that later intake. The current
workflow uses ordinary mode and reports the URI witnesses as unverified.

The job summary contains fixed witness names and checked source and
package hashes. Screenshots, synthetic credentials, packages and raw
daemon logs stay in ephemeral runner storage. The workflow has read-only
repository permissions.
