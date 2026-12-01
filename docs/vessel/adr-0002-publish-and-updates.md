# ADR 0002 · Vessel publishes on GitHub and updates from GitHub Releases

Date: 2026-12-01. Status: accepted.

[Decision Log]

- 목적과 의도: Vessel 1.0(Paseo 0.18.1 포크, [ADR 0001](adr-0001-fork-paseo.md))을 공개 저장소에서 내려받고, 데스크톱 앱이 스스로 업데이트되게 한다. 메인테이너 결정(2026-11-30): 공개 저장소 `github.com/Ingwannu/vessel`이 이 포크가 되고, 업데이트는 그 저장소의 GitHub Releases에서 받으며, 빌드는 GitHub Actions 러너(macOS 포함)에서 한다.
- 기존 구현 및 제약 조건: 포크 직후에는 업데이트 스위치가 꺼져 있었고(`publish: null`), 빌드는 Linux 빌드 호스트에서 Linux·Windows만 했다. Mac 호스트와 Apple Developer ID가 없다. upstream의 워크플로는 Paseo 서비스 배포와 Paseo 서명 비밀값에 묶여 있다. 공개 저장소에서 Actions는 무료다.
- 검토한 주요 대안: (1) upstream처럼 GitHub Releases + electron-updater GitHub provider, (2) 별도 업데이트 서버(generic provider, 주소는 비밀), (3) 자동 업데이트 없이 수동 다운로드만.
- 선택한 방식: (1). `electron-builder.yml`의 `publish`는 GitHub(`Ingwannu/vessel`), 업데이트 스위치는 켬. `.github/workflows/desktop-release.yml`이 `v*` 태그(또는 수동 실행)에서 macOS arm64·x64, Windows x64, Linux x64(AppImage, deb)를 빌드해 그 태그의 Release에 `latest.yml`, `latest-mac.yml`, `latest-linux.yml`과 함께 올린다. 비밀값은 `GITHUB_TOKEN`만 쓴다. macOS는 ad-hoc 서명이다.
- 다른 대안 대신 이 방식을 선택한 이유: upstream이 쓰는 경로라 업데이트·롤아웃·매니페스트 병합 코드와 스크립트를 그대로 쓴다. 서버도, 숨길 주소도 없다. (2)는 서버 운영과 비밀 관리가 필요하고, (3)은 사용자가 새 버전을 모른다.
- 장점, 단점 및 영향: Windows·Linux는 서명 없이도 자동 업데이트된다. macOS는 Developer ID 서명이 없어서 업데이트를 확인·알리기만 하고 설치는 손으로 한다(아래). 첫 실행에 서명 경고를 넘기는 단계가 있다(README). 릴리스마다 macOS 러너 시간이 들지만 공개 저장소라 비용은 없다.

## Repository

- `github.com/Ingwannu/vessel` `main` is this fork. The Rust version of Vessel moves to the `rust`
  branch of the same repository.
- Upstream stays `getpaseo/paseo` (fetch only, ADR 0001). The public tree carries no internal host
  names, addresses or local paths; build-host operating notes live outside the repository.
- `.github/`: workflows that deploy or publish Paseo's own services, or need Paseo's secrets, are
  removed: deploy-app, deploy-relay, deploy-website, docker, nix, nix-update-hash,
  release-notes-sync, android-apk-release and desktop-rollout. `FUNDING.yml` (Paseo's sponsor) is
  removed; the issue and PR templates speak about Vessel.
- `ci.yml` stays, without repository secrets: the provider keys it passed are gone, and the tests
  that use real providers are not in its suites. `desktop-packages.yml` stays (Linux package smoke
  on main and on PRs that touch packaging). Both start once Actions is enabled on the repository.

## Updates

- Feed: electron-updater's GitHub provider reads the latest Release of `Ingwannu/vessel` (public,
  no token). The switch is `APP_UPDATES_ENABLED` in
  `packages/desktop/src/features/app-updates-switch.ts`; unpackaged builds never check.
- `desktop-release.yml` keeps upstream's flow: a draft Release titled `Vessel <tag>`, one build job
  per platform, then one job that merges the arm64 and x64 macOS manifests, stamps the rollout and
  publishes the draft only when all three manifests exist. Rebuilding one platform of an existing
  tag (manual run, `platform` input) keeps the other platforms' manifests.
- Rollout: 0 hours by default (everyone at once). Upstream's 18-hour rollout holds 5% of installs
  as a canary, which needs a larger user base to mean anything. The manual run's `rollout_hours`
  input still stages a release.
- The token never reaches dependency code: checkouts do not persist it and build steps do not get
  it; only the release steps (`gh`) see it.
- In the app, the Apple Silicon download link (Rosetta notice) and its fallback point at the Vessel
  Releases (`VESSEL_RELEASES_URL` in `packages/app/src/constants/vessel.ts`).

## macOS build

- Built on GitHub's macOS runners: `macos-latest` for arm64, `macos-26-intel` for x64.
- Ad-hoc signature (`mac.identity: "-"`), no notarization, hardened runtime off, and
  `CSC_IDENTITY_AUTO_DISCOVERY=false` so a runner keychain identity is never picked up. The
  hardened runtime is off because its library validation refuses ad-hoc signed frameworks at
  launch. An ad-hoc signature is still needed: Apple Silicon does not run unsigned code.
- First launch: Gatekeeper blocks a downloaded app that Apple has not notarized. Users open it once
  with Control-click → Open (macOS 14 and earlier) or System Settings → Privacy & Security →
  Open Anyway (macOS 15 and later). README has the steps.
- **macOS auto-update needs a Developer ID signature.** Squirrel.Mac installs an update only if
  its signature satisfies the running app's designated requirement; an ad-hoc signature's
  requirement is the exact code hash, which no new build matches. Until Vessel signs with a
  Developer ID, the macOS app checks for updates and announces them, but installing from inside
  the app fails; users download the new `.dmg` from Releases. Signing later needs only the
  certificate secrets, removing `identity: "-"`, and turning the hardened runtime and notarization
  back on (upstream's settings).
- Windows (NSIS) and Linux (AppImage, deb) auto-update work unsigned: electron-updater checks the
  Windows publisher only when `publisherName` is configured, and Vessel configures none. Windows
  shows SmartScreen on first run.

## Version

- Vessel keeps upstream's version, 0.18.1. The first Vessel release tag is `v0.18.1` on this
  repository.
- Why: the daemon and the app check each plugin's `requirements.paseo` semver range against their
  own version (`packages/protocol/src/plugin-requirements.ts`). Plugins are written for Paseo, so a
  Vessel-only number would make every Paseo plugin requirement wrong. Each upstream merge
  (`git merge upstream/<tag>`) moves the version forward, so electron-updater sees a newer version
  with every merged Paseo release.
- Open: a Vessel-only fix between two upstream releases has no version scheme yet. A prerelease
  suffix (`0.18.1-vessel.1`) sorts below `0.18.1` and would not reach `0.18.1` installs; decide
  before the first such release.

## Before the first release

These are repository settings, not files:

- Enable Actions. Allow all actions, or at least GitHub's own actions plus `dorny/paths-filter`
  (used by `ci.yml`).
- `GITHUB_TOKEN` must be able to create Releases: `desktop-release.yml` requests
  `contents: write` per job. If the repository or account limits workflow permissions so that
  this request is refused, set Settings → Actions → General → Workflow permissions to
  "Read and write permissions".
- Push the tag `v0.18.1` after `main`; the workflow builds that tag.
