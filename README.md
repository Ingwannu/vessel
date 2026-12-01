<h1 align="center">Vessel</h1>

<p align="center">One window for your local AI coding agents: Claude Code, Codex, Copilot, OpenCode, Pi and more.</p>

Vessel is a development environment for running AI coding agents on your own machines. The daemon
runs next to your code and manages agents, worktrees, terminals and scripts; the desktop app, web
app and CLI connect to it. Agents run in parallel, each in its own worktree, and you review their
diffs, open pull requests and check their apps in the built-in browser.

## Download

Desktop builds are on the [Releases page](https://github.com/Ingwannu/vessel/releases):

| System                      | File                             |
| --------------------------- | -------------------------------- |
| macOS, Apple Silicon        | `Vessel-<version>-arm64.dmg`     |
| macOS, Intel                | `Vessel-<version>-x64.dmg`       |
| Windows, x64                | `Vessel-Setup-<version>-x64.exe` |
| Linux, x64 (any distro)     | `Vessel-x86_64.AppImage`         |
| Linux, x64 (Debian, Ubuntu) | `Vessel-<version>-amd64.deb`     |

The app checks the same page for updates. The builds are not signed with an Apple or Microsoft
certificate yet, so the first launch needs one extra step.

**macOS**

1. Open the `.dmg` and drag Vessel to Applications.
2. Open Vessel once. macOS refuses because Apple has not checked the app.
3. macOS 14 and earlier: Control-click (or right-click) Vessel in Applications, choose **Open**,
   then **Open** again. macOS 15 and later: open System Settings → Privacy & Security, scroll to
   the message about Vessel and click **Open Anyway**, then confirm.
4. If macOS says the app is damaged, run `xattr -dr com.apple.quarantine /Applications/Vessel.app`
   in Terminal and open it again.

On macOS the app tells you when a new version is out, but it cannot install it by itself until
Vessel is signed with an Apple Developer ID. Download the new `.dmg` from Releases and replace the
app in Applications.

**Windows**

1. Run `Vessel-Setup-<version>-x64.exe`.
2. If SmartScreen shows "Windows protected your PC", click **More info**, then **Run anyway**.

Updates install from inside the app.

**Linux**

- AppImage: `chmod +x Vessel-x86_64.AppImage`, then run it.
- deb: `sudo apt install ./Vessel-<version>-amd64.deb`.

Updates install from inside the app.

## Based on Paseo

Vessel 1.0 is a fork of [Paseo](https://github.com/getpaseo/paseo) 0.18.1 by Mohamed Boudra,
licensed under the Apache License 2.0. Vessel keeps Paseo's features and follows new Paseo releases
by merging them. See [LICENSE](LICENSE) and [NOTICE](NOTICE). Vessel is not affiliated with or
endorsed by the Paseo project.

What Vessel changes, and why, is recorded in:

- [docs/vessel/adr-0001-fork-paseo.md](docs/vessel/adr-0001-fork-paseo.md): the decision to fork and
  the rules the fork follows.
- [docs/vessel/adr-0002-publish-and-updates.md](docs/vessel/adr-0002-publish-and-updates.md): this
  repository, releases, desktop updates, unsigned builds and the version number.
- [docs/vessel/FORK-CHANGES.md](docs/vessel/FORK-CHANGES.md): every area that differs from upstream,
  for the next upstream merge.

Vessel runs next to an installed Paseo without sharing anything with it: its own data directory
(`~/.vessel-app`, `VESSEL_APP_HOME`), daemon port (7767), CLI command (`vessel-app`), deep-link
scheme and application ID.

The rest of the documentation under `docs/` and `public-docs/` is upstream Paseo's and still uses
Paseo names. Commands and behaviour match Vessel unless `docs/vessel/` says otherwise.

## Build

Requirements: Node.js 24 and npm. Install dependencies once from the repository root:

```bash
npm ci
```

| Goal                                 | Command                       |
| ------------------------------------ | ----------------------------- |
| Daemon and CLI packages              | `npm run build:server`        |
| Desktop app (Electron, current OS)   | `npm run build:desktop`       |
| Web app served by the daemon         | `npm run build:daemon-web-ui` |
| Type checks for all shipped packages | `npm run typecheck`           |
| Unit tests                           | `npm run test`                |

Desktop packages land in `packages/desktop/release/`. The test suites are heavy; run single files
with `npx vitest run <file>` during development. Releases are built by GitHub Actions
(`.github/workflows/desktop-release.yml`) when a `v*` tag is pushed. The full check run for a merge
uses a Linux build host; see [docs/vessel/build-linux-host.md](docs/vessel/build-linux-host.md).

`packages/website` is Paseo's marketing site. Vessel does not rebrand or ship it, and the root
`build`, `typecheck` and `test` scripts skip it.

## License

Apache License 2.0. Copyright (c) 2025-present Mohamed Boudra (Paseo) and 2026 Ingwannu (Vessel
modifications). See [LICENSE](LICENSE) and [NOTICE](NOTICE).
