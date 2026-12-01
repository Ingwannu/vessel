#!/usr/bin/env bash
# Vessel 1.0 (Paseo fork): install, build, verify and package on a Linux build host in one job.
#
# A job runner runs this file from a fresh checkout of the commit to build and sets OUT
# (logs, summary, sums: the only thing that comes back), ARTIFACTS (packages, stay on the
# build host), TMPDIR, npm_config_cache, PLAYWRIGHT_BROWSERS_PATH and CI=true.
# docs/vessel/build-linux-host.md explains the choices; this file keeps only the
# reasons a later edit must respect.
#
# VESSEL_BUILD_STAGES picks stages (default: all, in this order):
#   install build verify pack web desktop-linux desktop-win
# A runner that passes no extra environment needs a two-line wrapper job that
# exports VESSEL_BUILD_STAGES and runs this file.
set -uo pipefail
umask 022

: "${OUT:?OUT is set by the job runner}" "${ARTIFACTS:?ARTIFACTS is set by the job runner}"
STAGES=" ${VESSEL_BUILD_STAGES:-install build verify pack web desktop-linux desktop-win} "
LOGS=$OUT/logs
mkdir -p "$LOGS" "$ARTIFACTS"
: > "$OUT/steps.tsv"
: > "$OUT/tests.tsv"

# Upstream CI skips the onnxruntime CUDA download and the npm audit/fund calls.
export ONNXRUNTIME_NODE_INSTALL=skip NPM_CONFIG_AUDIT=false NPM_CONFIG_FUND=false
# npm ci runs the root `prepare` (lefthook install); hooks are useless on a build host.
export LEFTHOOK=0
# Electron and electron-builder downloads live next to the npm cache so later jobs reuse them.
export electron_config_cache=$HOME/cache/electron ELECTRON_CACHE=$HOME/cache/electron
export ELECTRON_BUILDER_CACHE=$HOME/cache/electron-builder
# The build host caps the job at 6 CPUs; vitest and Metro size their pools from nproc (8).
JOBS=6
# Metro's workers run out of heap on the generated protocol validator with Node's default.
BIG_HEAP=--max-old-space-size=8192
mkdir -p "$electron_config_cache" "$ELECTRON_BUILDER_CACHE"

failed=()
blocked=0

has_stage() { [[ $STAGES == *" $1 "* ]]; }

# step NAME CMD...: run CMD with output in logs/NAME.log, record rc and seconds.
step() {
    local name=$1 rc=0 t0
    shift
    printf '%s\n' "$name" > "$OUT/current"
    printf '%s start %s\n' "$(date -u +%T)" "$name"
    t0=$(date +%s)
    "$@" > "$LOGS/$name.log" 2>&1 || rc=$?
    printf '%s\t%s\t%s\n' "$name" "$rc" "$(($(date +%s) - t0))" >> "$OUT/steps.tsv"
    printf '%s end   %s rc=%s\n' "$(date -u +%T)" "$name" "$rc"
    if ((rc != 0)); then
        failed+=("$name")
        tail -n 40 "$LOGS/$name.log" | sed "s/^/  [$name] /"
    fi
    return "$rc"
}

# A failed fatal step stops every later stage: they would only fail on missing output.
fatal() {
    step "$@" && return 0
    blocked=1
    return 1
}

skip() {
    printf '%s\tskip\t0\t%s\n' "$1" "$2" >> "$OUT/steps.tsv"
    printf 'skip %s: %s\n' "$1" "$2"
}

collect() { # collect DEST GLOB...: copy matching release files into ARTIFACTS/DEST
    local dest=$ARTIFACTS/$1 found=0 f
    shift
    mkdir -p "$dest"
    for f in "$@"; do
        [[ -f $f && $f != *__uninstaller* ]] || continue
        cp -p -- "$f" "$dest/" && found=1
    done
    ((found)) || echo "collect: nothing matched $*" >&2
    ((found))
}

npm_ws() { npm run "$1" --workspace="$2" "${@:3}"; }

# vitest_step NAME WORKSPACE CMD...: CMD must end in vitest arguments (an npm script call ends in
# `--`). The JSON report gives exact counts and lets known-failures.txt name host-bound upstream
# failures; it stays in TMPDIR because it is several MB per suite.
vitest_step() {
    local name=$1 ws=$2 json=$TMPDIR/vitest/$1.json
    shift 2
    mkdir -p "$TMPDIR/vitest"
    step "$name" run_vitest "$name" "$ws" "$json" "$@" --reporter=default --reporter=json --outputFile.json="$json"
}

run_vitest() {
    local name=$1 ws=$2 json=$3 rc=0
    shift 3
    rm -f "$json"
    "$@" || rc=$?
    node scripts/vessel/vitest-report.mjs --name "$name" --workspace "$ws" --known scripts/vessel/known-failures.txt \
        --tsv "$OUT/tests.tsv" --log "$LOGS/$name.log" "$json" "$rc"
}

# On failure, print the formatter's own changes, then put the checkout back as committed.
format_check() {
    npm run format:check && return 0
    npm run format > /dev/null
    git --no-pager diff
    git checkout -- .
    return 1
}

# Agent CLIs that provider tests look up on PATH, installed as upstream CI does (no login, no keys).
agent_clis() {
    npm install --prefix "$TMPDIR/agent-clis" --no-audit --no-fund @anthropic-ai/claude-code opencode-ai @openai/codex@0.105.0
}

run_install() {
    fatal npm-ci node scripts/npm-retry.mjs ci
    step env-info bash -c 'node -v; npm -v; git rev-parse HEAD; nproc; free -g; df -h /; wine --version; gh --version; ruby --version; command -v xvfb-run'
}

run_build() {
    fatal build-server npm run build:server
    fatal build-app-deps npm run build:app-deps
}

# The repo's own checks, as upstream CI runs them, except packages/website (Paseo's
# marketing site, not shipped by Vessel), e2e/integration suites that need agent
# logins, provider keys or a full display session, and the macOS/Windows-only jobs.
# scripts/ mixes node:test files (CI runs them) with three vitest files CI never runs.
run_verify() {
    local ws node_tests vitest_tests
    node_tests=$(grep -l 'node:test' scripts/*.test.mjs scripts/oxlint/*.test.mjs)
    vitest_tests=$(grep -l 'from "vitest"' scripts/*.test.mjs scripts/oxlint/*.test.mjs)
    # shellcheck disable=SC2086 # file lists without spaces
    step test-scripts node --test $node_tests
    # shellcheck disable=SC2086
    [[ -n $vitest_tests ]] && vitest_step test-scripts-vitest root npx vitest run $vitest_tests
    step lint npm run lint
    step format-check format_check
    for ws in highlight relay protocol client plugin builtin-plugins server cli app desktop expo-two-way-audio; do
        step "typecheck-$ws" npm_ws typecheck "@getpaseo/$ws"
    done
    if step agent-clis agent_clis; then
        export PATH=$TMPDIR/agent-clis/node_modules/.bin:$PATH
    fi
    for ws in highlight relay protocol client plugin builtin-plugins; do
        vitest_step "test-$ws" "@getpaseo/$ws" npm_ws test "@getpaseo/$ws" --
    done
    vitest_step test-server @getpaseo/server npm_ws test:unit @getpaseo/server -- --maxWorkers=$JOBS
    vitest_step test-cli @getpaseo/cli npm_ws test:unit @getpaseo/cli -- --maxWorkers=$JOBS
    vitest_step test-desktop @getpaseo/desktop npm_ws test @getpaseo/desktop -- --maxWorkers=$JOBS
    # The app suite has a browser project (vitest + Playwright Chromium).
    if step playwright-chromium npx playwright install chromium; then
        vitest_step test-app @getpaseo/app npm_ws test @getpaseo/app -- --maxWorkers=$JOBS
    else
        skip test-app "playwright chromium install failed"
        failed+=(test-app)
    fi
}

# Same seven packages and order as scripts/publish-release-packages.mjs. Each
# package's prepack does a clean build; the server's also bundles the web UI.
run_pack() {
    local ws
    mkdir -p "$ARTIFACTS/npm"
    for ws in highlight relay protocol client plugin server cli; do
        fatal "pack-$ws" env NODE_OPTIONS=$BIG_HEAP npm pack --workspace="@getpaseo/$ws" --pack-destination "$ARTIFACTS/npm"
    done
    step check-server-tarball bash -c 'tar -tzf "$1"/getpaseo-server-*.tgz | grep -qx package/dist/server/web-ui/index.html' _ "$ARTIFACTS/npm"
    step smoke-cli-tarball smoke_cli
}

# Install the packed CLI with its packed dependencies into a scratch prefix and
# ask it for its version. Never starts a daemon.
smoke_cli() {
    local prefix=$TMPDIR/cli-smoke bin
    rm -rf "$prefix" && mkdir -p "$prefix/home"
    npm install --prefix "$prefix" --no-audit --no-fund "$ARTIFACTS"/npm/*.tgz
    bin=$(node -p 'Object.keys(require(process.argv[1]).bin)[0]' "$prefix/node_modules/@getpaseo/cli/package.json")
    HOME=$prefix/home VESSEL_APP_HOME=$prefix/home/app PASEO_HOME=$prefix/home/app \
        "$prefix/node_modules/.bin/$bin" --version
}

# The server prepack leaves the browser export in packages/app/dist. Reuse it
# when it is the one the server tarball carries; build it otherwise.
run_web() {
    local version
    version=$(node -p 'require("./package.json").version')
    if ! cmp -s packages/app/dist/index.html packages/server/dist/server/web-ui/index.html; then
        fatal build-web env NODE_OPTIONS=$BIG_HEAP npm run build:daemon-web-ui || return
    fi
    mkdir -p "$ARTIFACTS/web"
    step pack-web tar -C packages/app/dist -czf "$ARTIFACTS/web/vessel-web-$version.tar.gz" .
}

# Linux targets come from the command line: the builder config also lists rpm and
# tar.gz, which need rpmbuild on the host and which Vessel does not ship.
# PASEO_DESKTOP_SMOKE makes after-pack launch the unpacked app under xvfb, as the
# upstream release does; a missing xvfb-run fails the run instead of skipping it.
run_desktop_linux() {
    local smoke=1
    if ! command -v xvfb-run > /dev/null; then
        smoke=0
        skip smoke-desktop-linux "xvfb-run is not installed"
        failed+=(smoke-desktop-linux)
    fi
    rm -rf packages/desktop/release
    step desktop-linux env NODE_OPTIONS=$BIG_HEAP PASEO_DESKTOP_SMOKE=$smoke \
        PASEO_DESKTOP_SMOKE_ARTIFACT_DIR="$ARTIFACTS/desktop-smoke/unpacked" \
        npm run build:desktop -- --publish never --linux AppImage deb --x64 || return
    step check-natives-linux node scripts/vessel/check-native-binaries.mjs packages/desktop/release/linux-unpacked linux
    ((smoke)) && step smoke-appimage env PASEO_DESKTOP_SMOKE_ARTIFACT_DIR="$ARTIFACTS/desktop-smoke/appimage" \
        node scripts/vessel/smoke-appimage.cjs packages/desktop/release
    step collect-linux collect desktop packages/desktop/release/*.AppImage packages/desktop/release/*.deb \
        packages/desktop/release/*-linux.yml
    step deb-info bash -c 'for f in "$1"/*.deb; do dpkg-deb --info "$f"; done' _ "$ARTIFACTS/desktop"
}

# Windows reuses the Linux run's main-process build and Electron renderer export,
# so only electron-builder runs again. Run desktop-linux first.
run_desktop_win() {
    if [[ ! -f packages/desktop/dist/main.js || ! -f packages/app/dist/index.html ]]; then
        skip desktop-win "desktop-linux output is missing"
        failed+=(desktop-win)
        return
    fi
    fatal stage-win32 node scripts/vessel/stage-win32-natives.mjs stage --os win32 --cpu x64 || return
    # NSIS runs a throwaway 32-bit installer under wine only to extract the uninstaller.
    # The build host's wine cannot run 32-bit programs, so a toolset whose bin/wine is
    # nsis-uninstaller.cjs extracts it in JS instead (see that file).
    local shim=$TMPDIR/nsis-wine
    mkdir -p "$shim/bin" "$shim/lib" "$shim/wine-home"
    printf '#!/bin/sh\nexec node "%s/scripts/vessel/nsis-uninstaller.cjs" "$@"\n' "$PWD" > "$shim/bin/wine"
    chmod 755 "$shim/bin/wine"
    if step desktop-win env ELECTRON_BUILDER_WINE_TOOLSET_DIR="$shim" bash -c 'cd packages/desktop &&
        npx electron-builder --config electron-builder.yml --publish never --win nsis --x64'; then
        step check-natives-win node scripts/vessel/check-native-binaries.mjs packages/desktop/release/win-unpacked win32
        step collect-win collect desktop packages/desktop/release/*.exe packages/desktop/release/*.exe.blockmap \
            packages/desktop/release/latest.yml
    fi
    step restore-win32 node scripts/vessel/stage-win32-natives.mjs restore
}

test_counts() { # counts from the vitest report, or the node:test summary of a log
    local row
    row=$(awk -F'\t' -v n="$1" '$1 == n { print "tests " $2 ", passed " $3 ", failed " $4 ", skipped " $5 ", known " $6 }' \
        "$OUT/tests.tsv" 2> /dev/null)
    if [[ -n $row ]]; then
        echo "$row"
        return
    fi
    sed -E 's/\x1b\[[0-9;]*m//g' "$LOGS/$1.log" 2> /dev/null | grep -aE '^[^ ]+ (tests|pass|fail|skipped) [0-9]+$' |
        sed -E 's/^[^ ]+ //' | paste -sd ',' -
}

write_summary() {
    local name rc secs note
    # Smoke screenshots stay on the build host; their text logs come back for diagnosis.
    if [[ -d $ARTIFACTS/desktop-smoke ]]; then
        (cd "$ARTIFACTS" && find desktop-smoke -type f \( -name '*.log' -o -name '*.txt' \) -size -4M \
            -exec cp --parents -t "$LOGS" {} +)
    fi
    {
        echo "# Vessel fork build $(cat "$OUT/commit" 2> /dev/null || git rev-parse HEAD)"
        echo
        echo "- started $(cat "$OUT/started.utc" 2> /dev/null), summary $(date -u +%FT%TZ)"
        echo "- stages:$STAGES"
        echo "- failed: ${failed[*]:-none}"
        echo
        echo "## Steps (name rc seconds tests)"
        echo
        while IFS=$'\t' read -r name rc secs note; do
            [[ $rc == skip ]] && { echo "- $name skipped: $note"; continue; }
            echo "- $name rc=$rc ${secs}s $(test_counts "$name")"
        done < "$OUT/steps.tsv"
        echo
        echo "## Artifacts (bytes path)"
        echo
        (cd "$ARTIFACTS" && find . -path ./desktop-smoke -prune -o -type f -printf '- %s %P\n' | sort -k3)
        echo
        echo "macOS is not built here: .github/workflows/desktop-release.yml builds it on GitHub's macOS runners."
    } > "$OUT/summary.md"
    (cd "$ARTIFACTS" && find . -path ./desktop-smoke -prune -o -type f -printf '%P\0' | sort -z | xargs -0r sha256sum) > "$OUT/SHA256SUMS"
}

has_stage install && run_install
((blocked)) || ! has_stage build || run_build
((blocked)) || ! has_stage verify || run_verify
((blocked)) || ! has_stage pack || run_pack
((blocked)) || ! has_stage web || run_web
((blocked)) || ! has_stage desktop-linux || run_desktop_linux
((blocked)) || ! has_stage desktop-win || run_desktop_win
write_summary
printf 'done\n' > "$OUT/current"
cat "$OUT/summary.md"
((${#failed[@]} == 0))
