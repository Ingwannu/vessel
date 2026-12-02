#!/usr/bin/env bash
# Run from the integrated native worktree under the writer's admitted Build host unit.
set -euo pipefail

: "${ARTIFACTS:?Build host work directory is required}"
: "${OUT:?Build host receipt directory is required}"
target_set="${VESSEL_GPUI_TARGETS:-both}"
if [[ "$target_set" == linux-x64 ]]; then
    export PATH="$HOME/cache/vessel-release-1.98.1/bin:$PATH"
elif [[ "$target_set" == both && -z "${VESSEL_TOOLS_DIR:-}" ]]; then
    : "${TMPDIR:?Build host temporary directory is required}"
    cache="$HOME/cache/vessel-release-1.98.1"
    VESSEL_TOOLS_DIR="$(mktemp -d "$TMPDIR/vessel-gpui-tools.XXXXXXXX")"
    # Share the existing SDK and tool binaries; Wine gets a fresh prefix.
    for directory in bin fxc xwin-cache; do
        [[ -d "$cache/$directory" ]] || { echo "missing $cache/$directory" >&2; exit 2; }
        ln -s "$cache/$directory" "$VESSEL_TOOLS_DIR/$directory"
    done
fi
export VESSEL_TOOLS_DIR
label="${VESSEL_GPUI_LABEL:-1.0.0}"
VESSEL_GPUI_TARGETS="$target_set" \
    spikes/release/paseo-desktop/build.sh "$label" "$ARTIFACTS/vessel-gpui"
cp "$ARTIFACTS/vessel-gpui/"{SHA256SUMS,build.txt} "$OUT/"
