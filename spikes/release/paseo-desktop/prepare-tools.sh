#!/usr/bin/env bash
# First-run setup under the admitted Build host build account. Reuse a provisioned
# VESSEL_TOOLS_DIR when available; no system package installation occurs here.
set -euo pipefail
: "${VESSEL_TOOLS_DIR:?set VESSEL_TOOLS_DIR to the native Windows release tools directory}"
here="$(cd "$(dirname "$0")" && pwd)"
case "$VESSEL_TOOLS_DIR" in
    /*) ;;
    *) echo "VESSEL_TOOLS_DIR must be an absolute path" >&2; exit 2 ;;
esac
mkdir -p "$VESSEL_TOOLS_DIR"
cd "$here/../../native" # Use the same pinned Rust toolchain as the desktop.
if [[ ! -x "$VESSEL_TOOLS_DIR/bin/cargo-xwin" ]]; then
    cargo install --locked --root "$VESSEL_TOOLS_DIR" --version =0.23.1 cargo-xwin
fi
if [[ ! -x "$VESSEL_TOOLS_DIR/bin/resvg" ]]; then
    cargo install --locked --root "$VESSEL_TOOLS_DIR" --version =0.50.0 resvg
fi
if [[ ! -f "$VESSEL_TOOLS_DIR/fxc/fxc.exe" || ! -f "$VESSEL_TOOLS_DIR/fxc/d3dcompiler_47.dll" ]]; then
    python3 -I "$here/../tools/fetch-fxc.py" "$VESSEL_TOOLS_DIR/fxc"
fi
