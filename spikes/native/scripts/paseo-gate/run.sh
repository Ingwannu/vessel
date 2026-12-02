#!/usr/bin/env bash
# One writer-owned job; daemon and desktop live in the same admitted seat.
set -euo pipefail
umask 077

: "${OUT:?set by the build seat}" "${ARTIFACTS:?set by the build seat}" "${TMPDIR:?set by the build seat}"
: "${GATE_NATIVE_BIN:?point to the integrated paseo-desktop build}"
[[ $EUID != 0 ]] || { echo "Use the unprivileged build account" >&2; exit 2; }

gate=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
native=$(git -C "$gate" rev-parse --show-toplevel)
pin=7d74ecb74dc4502b90ad11a9c3a97d4ab9db2302
bare=${GATE_DAEMON_BARE:-$HOME/vessel-fork.git}
mkdir -p "$OUT/paseo-gate" "$ARTIFACTS/paseo-gate"
out=$(realpath "$OUT/paseo-gate")
artifacts=$(realpath "$ARTIFACTS/paseo-gate")
scratch=$(mktemp -d "$TMPDIR/paseo-gate.XXXXXXXX")
fork=$scratch/fork
# Logs and screenshots with application output stay inside the seat. The fetched
# receipt contains controlled checkpoint names, exit statuses and hashes.
mkdir "$artifacts/${scratch##*/}"
private="$artifacts/${scratch##*/}"
trap 'rm -rf -- "$scratch"' EXIT

git -C "$bare" cat-file -e "$pin^{commit}"
git -C "$native" diff --quiet HEAD --
git clone --quiet --shared --no-checkout -- "$bare" "$fork"
git -C "$fork" -c advice.detachedHead=false checkout --quiet --detach "$pin"
{
    printf 'native\t%s\n' "$(git -C "$native" rev-parse HEAD)"
    printf 'daemon\t%s\n' "$(git -C "$fork" rev-parse HEAD)"
    printf 'account_uid_gid\t%s:%s\n' "$(id -u)" "$(id -g)"
    printf 'desktop_sha256\t%s\n' "$(sha256sum < "$GATE_NATIVE_BIN" | cut -d ' ' -f 1)"
    printf 'private_artifact_dir\t%s\n' "${private##*/}"
} > "$out/provenance.tsv"

build_daemon() (
    cd "$fork"
    # The pinned fork already owns lockfile retries and the daemon build graph.
    # Do not build Metro or Electron as a prerequisite for native runtime rows.
    export ONNXRUNTIME_NODE_INSTALL=skip NPM_CONFIG_AUDIT=false NPM_CONFIG_FUND=false LEFTHOOK=0
    node scripts/npm-retry.mjs ci && npm run build:server
)
if ! build_daemon > "$private/bootstrap.log" 2>&1; then
    echo "Pinned daemon bootstrap failed; see private bootstrap.log" >&2
    python3 "$gate/scenario.py" --bootstrap-failed "$out"
    exit 1
fi

if [[ ${GATE_BUILD_ELECTRON:-0} == 1 ]]; then
    (
        cd "$fork"
        # Reuse the fork job, including unpacked and AppImage Electron smokes.
        OUT="$private/fork-results" ARTIFACTS="$private/fork-packages" \
            VESSEL_BUILD_STAGES=desktop-linux bash scripts/vessel/build-all.sh
    ) > "$private/electron-build.log" 2>&1 && export GATE_ELECTRON_RELEASE="$fork/packages/desktop/release"
fi

# xvfb-run uses an ephemeral TCP-disabled display and per-run Xauthority file.
# Its DISPLAY and XAUTHORITY are the only display inputs shared with the app.
xvfb-run -a -e "$private/xvfb.log" -s '-screen 0 1600x1000x24 -nolisten tcp' \
    python3 "$gate/scenario.py" "$fork" "$scratch" "$out" "$private"
