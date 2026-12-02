#!/usr/bin/env bash
# Build the same standalone app with Finder's bundle layout on Apple Silicon.
set -euo pipefail

if [[ $# != 2 || ! "$1" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
    echo "usage: $0 MAJOR.MINOR.PATCH NEW_OUTPUT_DIRECTORY" >&2
    exit 2
fi
if [[ "$(uname -s)" != Darwin || "$(uname -m)" != arm64 ]]; then
    echo "an Apple Silicon macOS runner is required" >&2
    exit 2
fi
label=$1
here="$(cd "$(dirname "$0")" && pwd)"
repo="$(cd "$here/../../.." && pwd)"
parent="$(cd "$(dirname "$2")" && pwd)"
output="$parent/$(basename "$2")"
if [[ -e "$output" || -L "$output" ]]; then
    echo "output must be a new directory: $output" >&2
    exit 2
fi
commit="$(git -C "$repo" rev-parse HEAD)"
git -C "$repo" diff --quiet HEAD -- ||
    { echo "build from a clean tracked checkout" >&2; exit 2; }

scratch="$(mktemp -d "$parent/.vessel-gpui.XXXXXXXX")"
trap 'rm -rf -- "$scratch"' EXIT
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$scratch/target}"
case "$CARGO_TARGET_DIR" in
    /*) ;;
    *) echo "CARGO_TARGET_DIR must be an absolute path" >&2; exit 2 ;;
esac

(cd "$repo/web" && npm ci --no-audit --no-fund)
"$repo/spikes/native/scripts/fonts.sh" "$scratch/fonts"
unset VESSEL_UPDATE_KEY VESSEL_UPDATE_CHANNEL VESSEL_UPDATE_FEED VESSEL_UPDATE_FEED_FILE VESSEL_UPDATE_SECRET
export VESSEL_BUILD_LABEL="$label" MACOSX_DEPLOYMENT_TARGET=15.0
(
    cd "$repo/spikes/native"
    # A bundle can authenticate and receive frame callbacks with GPUI's no-op text backend.
    # Verify the selected platform backend before accepting the package for GUI tests.
    cargo tree --locked --target aarch64-apple-darwin --package vessel-app --features paseo-desktop \
        --edges normal --prefix none --format '{p}|,{f},' |
        awk -F '[|]' '$1 ~ /^gpui-pre-macos v/ && $2 ~ /,font-kit,/ { print; found = 1 }
                     END { if (!found) print "macOS GPUI text backend missing" > "/dev/stderr"; exit !found }'
    cargo build --locked --release --package vessel-app --bin vessel-app --features paseo-desktop
)
binary="$CARGO_TARGET_DIR/release/vessel-app"
[[ "$(lipo -archs "$binary")" == arm64 ]] ||
    { echo "the macOS binary must be arm64" >&2; exit 1; }

bundle="$scratch/Vessel GPUI.app"
contents="$bundle/Contents"
resources="$contents/Resources"
install -d "$contents/MacOS" "$resources/licenses"
install -m 0755 "$binary" "$contents/MacOS/vessel-gpui"
install -m 0644 "$repo/LICENSE.md" "$here/README.txt" "$resources/"
install -m 0644 "$repo/spikes/native"/assets/fonts/*-OFL.txt \
    "$here"/../licenses/gpui-{pre,base}-Apache-2.0.txt "$resources/licenses/"
for notice in "$repo"/docs/design/agent-marks/*.txt; do
    [[ -f "$notice" ]] || continue
    install -m 0644 "$notice" "$resources/licenses/"
done

# Finder takes its scaled icon from one .icns. Use the same brand source
# as the Linux desktop entry and Windows installer.
python3 -I "$here/../tools/make-icons.py" "$repo/docs/design/brand/vessel-mark.svg" "$scratch/icons" --tiles-only
iconset="$scratch/VesselGPUI.iconset"
mkdir "$iconset"
for size in 16 32 128 256 512; do
    cp "$scratch/icons/tile-$size.png" "$iconset/icon_${size}x${size}.png"
    pixels=$((size * 2))
    scaled="$scratch/icons/tile-$pixels.png"
    if [[ ! -f "$scaled" ]]; then
        resvg --width "$pixels" --height "$pixels" "$scratch/icons/tile.svg" "$scaled"
    fi
    cp "$scaled" "$iconset/icon_${size}x${size}@2x.png"
done
iconutil -c icns -o "$resources/vessel-gpui.icns" "$iconset"

sed "s/{VERSION}/$label/g" "$here/Info.plist.in" >"$contents/Info.plist"
plutil -lint "$contents/Info.plist"
# Ad-hoc signing seals the bundle for local testing without a Developer ID.
codesign --force --sign - "$bundle"
codesign --verify --strict "$bundle"

mkdir "$scratch/artifacts"
(
    cd "$scratch/artifacts"
    archive="Vessel-GPUI-$label-macos-arm64.zip"
    ditto -c -k --sequesterRsrc --keepParent "$bundle" "$archive"
    printf 'source_commit=%s\nbuild_label=%s\n' "$commit" "$label" >build.txt
    shasum -a 256 "$archive" build.txt >SHA256SUMS
    shasum -a 256 -c SHA256SUMS
)
mkdir "$output"
mv "$scratch/artifacts/"* "$output/"
