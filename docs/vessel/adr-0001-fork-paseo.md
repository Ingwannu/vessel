# ADR 0001 · Vessel 1.0 is a fork of Paseo 0.18.1

Date: 2026-11-30. Status: accepted.

[Decision Log]

- 목적과 의도: 메인테이너가 "TS 코드를 그대로 가져오더라도 빨리 완성부터, 천천히 고쳐 나가도 된다"고 했다. Vessel의 목표는 Paseo와 같은 기능이다.
- 기존 구현 및 제약 조건: Rust 재작성(Rust 노드, GPUI 네이티브, React 페이지)은 Paseo 0.18.1 기능 목록 1,480행 중 107행만 확정됐다(2026-11-30). 확정은 일주일에 약 13행이다. Paseo는 Apache-2.0이다.
- 검토한 주요 대안: (1) Paseo 통째 포크, (2) Paseo 앱 UI(TS)만 가져오고 Rust 노드가 Paseo 프로토콜을 말하게 함, (3) Rust 구조를 유지하고 빠진 기능만 TS로 채움.
- 선택한 방식: (1). Paseo 0.18.1 모노레포(서버, 앱 웹/데스크톱, CLI, relay, plugin SDK)를 Vessel 이름으로 낸다. Rust 노드와 GPUI 네이티브는 2번 트랙으로 계속해서 나중에 기능별로 갈아끼운다.
- 다른 대안 대신 이 방식을 선택한 이유: 기능 100%에 바로 닿는 유일한 길이다. (2)와 (3)은 노드 기능을 Rust로 계속 채워야 해서 완성이 멀다.
- 장점, 단점 및 영향: 장점은 즉시 완성되고, upstream 병합으로 새 Paseo를 따라갈 수 있다는 것이다. 단점은 당분간 Electron/Node이고 Rust 트랙과 코드베이스가 둘이라는 것이다. upstream 병합을 쉽게 하려고 차이를 최소로 유지한다.

## Rules for the fork

- **Upstream:** remote `upstream` = getpaseo/paseo, fetch only (push disabled). Follow new Paseo releases with `git merge upstream/<tag>`.
- **Minimal diff:** change only what a user sees or what would collide with a real Paseo install. Keep internal package names (`@getpaseo/*`), protocol message names, internal identifiers and file layout. Prefer one central constant over many edits.
- **Coexistence with a real Paseo and with Rust Vessel dev builds on the same machine** (the maintainer runs both):
  - data home: `~/.vessel-app`, env `VESSEL_APP_HOME`. Never read `PASEO_HOME`, because Paseo sets it in agent shells.
  - default daemon port: 7767 (Paseo uses 6767; Rust Vessel dev builds use 7077, 18220 and 18221).
  - deep-link scheme: `vessel-app`. Desktop appId: `net.teamwicked.vessel.app`.
  - CLI binary: `vessel-app`. The Rust CLI is `vessel`.
  - service and process names say `vessel-app`.
  - These names are unified when the Rust track replaces parts.
- **No Paseo infrastructure:** no relay.paseo.sh, app.paseo.sh, Paseo update feeds or Paseo telemetry. Relay and hosted web app are off by default until Vessel runs its own. Desktop auto-update reads the GitHub Releases of this repository ([ADR 0002](adr-0002-publish-and-updates.md)).
- **Brand:** product name "Vessel", Vessel marks and icons. "Paseo" stays only in attribution (NOTICE, About, docs) and in internal identifiers.
- **License:** keep `LICENSE` (Apache-2.0). Add a `NOTICE` saying Vessel is based on Paseo (© Mohamed Boudra, Apache-2.0) and that Vessel modified it. Do not use the Paseo name or logo as Vessel's brand.
- **Records:** author Ingwannu; no tool attribution, no `wip` commits.
- **Builds:** releases build on GitHub Actions ([ADR 0002](adr-0002-publish-and-updates.md)); the full check run uses a Linux build host ([build-linux-host.md](build-linux-host.md)), not a development machine. On a machine that also runs Paseo, do not touch its daemon, `~/.paseo`, or port 6767.
