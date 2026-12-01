# Building and verifying Vessel 1.0 on a Linux build host

Two paths build Vessel:

- **Releases** run on GitHub Actions (`.github/workflows/desktop-release.yml`): macOS, Windows and
  Linux desktop packages for a `v*` tag, published to the GitHub Release. See
  [ADR 0002](adr-0002-publish-and-updates.md).
- **Verification** of a merged fork runs as one job on a Linux build host:
  `scripts/vessel/build-all.sh` installs, builds, runs every check and packages Linux, Windows and
  the npm tarballs, so one run reports everything before anyone installs a package. This page
  covers that job.

## Run it

A job runner starts `scripts/vessel/build-all.sh` from a fresh checkout of the commit to build and
sets:

- `OUT`: logs, summary and checksums. This is all the job needs to bring back.
- `ARTIFACTS`: packages. They can stay on the build host.
- `TMPDIR`, `npm_config_cache`, `PLAYWRIGHT_BROWSERS_PATH` and `CI=true`.

`OUT` receives `summary.md` (steps, seconds, test counts, artifact sizes), `SHA256SUMS`,
`steps.tsv`, `tests.tsv` and one log per step under `logs/` (smoke text logs included).
`ARTIFACTS` receives `npm/` (the seven public tarballs), `web/` (browser build), `desktop/`
(AppImage, deb, NSIS installer), and `desktop-smoke/` (smoke screenshots).

`VESSEL_BUILD_STAGES` picks stages (`install build verify pack web desktop-linux desktop-win`).
If the runner passes no extra environment, a partial run uses a wrapper job that exports it and
runs the script from the checkout.

## What it runs

- `npm ci`, `build:server`, `build:app-deps`.
- Verification: lint, format check (on failure the log shows the formatter's diff), the
  `node:test` and vitest files under `scripts/`, typecheck and unit tests per workspace.
  Every check runs even after another fails, so one job reports everything. Agent CLIs
  (`claude`, `opencode`, `codex`) are installed into the job's TMPDIR as upstream CI does,
  without logins or keys.
- Vitest steps write a JSON report; `scripts/vessel/vitest-report.mjs` turns it into exact
  counts and passes the step only if every failure is listed, by full test name, in
  `scripts/vessel/known-failures.txt`. List only failures with an upstream cause, each with
  its reason, and delete the line when upstream fixes it.
- `npm pack` of the seven packages that upstream publishes, in its order. Their `prepack`
  scripts do clean builds; the server's also bundles the web UI. The packed CLI is installed
  into a scratch prefix and asked for `--version`.
- `build:desktop` for Linux x64 (AppImage, deb) with upstream's packaged smoke
  (`PASEO_DESKTOP_SMOKE`: after-pack launches the unpacked app under xvfb), then
  `scripts/vessel/smoke-appimage.cjs` launches the AppImage file itself with the same smoke.
  Then electron-builder again for Windows x64 (NSIS, unsigned).

Left out on purpose:

- `packages/website`: Paseo's marketing site, not part of Vessel.
- iOS, Android and macOS. macOS needs a Mac; the release workflow builds it on GitHub's macOS
  runners.
- E2E and integration suites (server integration, CLI local E2E, Playwright app E2E,
  desktop lifecycle E2E): they need agent logins, provider keys or a full display session.
- Upstream's installed-package smoke (`linux-artifact-smoke.js`): it installs the deb into
  `/opt`, which needs root. `.github/workflows/desktop-packages.yml` runs it on GitHub.
- Linux rpm and tar.gz targets: they need `rpmbuild`, and Vessel does not ship them.

The build host needs `xvfb-run`, `gh` (unauthenticated) and `ruby`: the smoke, the forge
service tests and the iOS workflow contract test call them. A missing `xvfb-run` fails the run.
Keep GitHub tokens off the build host.

## Windows from Linux

Upstream builds the Windows package on a Windows runner. The build host is Linux, and `npm ci`
only installs the Linux variants of platform packages, while the builder config has
`npmRebuild: false`. `scripts/vessel/stage-win32-natives.mjs` walks `package-lock.json`
from `packages/desktop`, fetches the win32-x64 packages of that closure with `npm pack`,
checks each against the lockfile integrity, and moves the Linux-only ones aside for the
Windows run, together with same-named copies higher up that Node would otherwise fall through
to. It also puts back esbuild's published `bin/esbuild` launcher, which esbuild's install step
overwrites with the Linux binary. `restore` undoes all of it, also after a failed stage.
`scripts/vessel/check-native-binaries.mjs` then reads the magic bytes of every binary in the
unpacked app and fails on a foreign format, or on an addon package with no binary for the target.

electron-builder edits the Windows executable with a JS library and runs `makensis` from
its own download. It runs wine once, on a throwaway 32-bit installer whose only job is to
write the uninstaller. Ubuntu's wine 9 cannot run 32-bit programs without i386 multiarch, and
electron-builder's own wine 11 bundle (`toolsets.wine` 1.0.1) ships without its Windows-side
DLLs. So the job points `ELECTRON_BUILDER_WINE_TOOLSET_DIR` at a stand-in whose `bin/wine` is
`scripts/vessel/nsis-uninstaller.cjs`: it reads the uninstaller out of the installer with
electron-builder's `UninstallerReader`, as electron-builder itself does on macOS. It depends
on electron-builder 26.18.0 internals and fails the step, not the package, if they move.

## Names the job does not hard-code

Artifacts are picked by extension, the CLI binary is read from the packed CLI's `bin`
field, and the web archive is `vessel-web-<version>.tar.gz`. The identity and brand changes
(product name, appId, bin name) need no edit here.

## Decision log

- Purpose: one command that proves the merged fork builds, passes its own checks, and yields
  installable Linux and Windows packages plus npm tarballs, before anyone installs them.
- Constraints: development machines do not build (a live Paseo daemon may run there). The build
  host is shared and Linux only: one job at a time, limited CPUs and memory, only logs come back.
- Alternatives: (1) reuse upstream's GitHub Actions workflows; (2) build the Windows package
  on a Windows VM; (3) cross-build Windows on the Linux build host with staged platform packages.
- Chosen: (3), with upstream's npm scripts as the building blocks, so the job follows
  upstream changes to `build:*` scripts without edits.
- Why: when this job was written, the fork had no public repository, so (1) had no runners and
  upstream's workflows needed Paseo's publishing secrets. (2) needs a host that does not exist.
  Releases moved to GitHub Actions with ADR 0002; this job stays as the full check run, which the
  release workflow does not do.
- Trade-offs: the Windows package is not smoke-tested on Windows here (the release workflow builds
  and smokes it on a Windows runner). The binary check covers the known cross-build failure, a
  wrong-platform addon. Running every check in one job makes it long (about 25 minutes,
  2026-11-30), but the results come back together.
