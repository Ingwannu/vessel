#!/usr/bin/env bash
# Build a separate renderer diagnostic from an already verified ordinary bundle.
set -euo pipefail

if [[ $# != 4 || ! "$4" =~ ^[a-f0-9]{64}$ ]]; then
    echo "usage: $0 ORDINARY_PACKAGES NEW_OUTPUT_DIRECTORY APPLE_CRATE ORDINARY_MANIFEST_SHA256" >&2
    exit 2
fi
if [[ "$(uname -s)" != Darwin || "$(uname -m)" != arm64 ]]; then
    echo "an Apple Silicon macOS runner is required" >&2
    exit 2
fi

umask 077
here="$(cd "$(dirname "$0")" && pwd)"
repo="$(cd "$here/../../.." && pwd)"
ordinary="$(cd "$1" && pwd)"
parent="$(cd "$(dirname "$2")" && pwd)"
output="$parent/$(basename "$2")"
archive="$(cd "$(dirname "$3")" && pwd)/$(basename "$3")"
ordinary_manifest="$4"
if [[ -e "$output" || -L "$output" ]]; then
    echo "diagnostic output must be a new directory" >&2
    exit 2
fi

source_commit="$(git -C "$repo" rev-parse HEAD)"
prep="$here/metal-diagnostic/prepare.py"
label="$(python3 -B "$prep" verify-ordinary "$ordinary" "$source_commit" "$ordinary_manifest")"
bundle_name="Vessel-GPUI-$label-macos-arm64.zip"
scratch="$(mktemp -d "$parent/.vessel-metal.XXXXXXXX")"
trap 'rm -rf -- "$scratch"' EXIT
source="$scratch/source"
mkdir "$source" "$scratch/bundle" "$scratch/artifacts"
git -C "$repo" archive "$source_commit" | tar -x -C "$source"

# Read from the verified registry archive. The cache and ordinary worktree
# are shared and must retain their original source and lock.
python3 -B "$prep" prepare-overlay "$archive" "$here/metal-diagnostic/renderer.patch" \
    "$source/spikes/native/Cargo.lock" "$scratch"
# The ordinary build prepared the embedded fonts in this checkout. Reuse
# those exact bytes and leave its npm inputs and font cache alone.
fonts="$repo/spikes/native/assets/fonts"
shadow_fonts="$source/spikes/native/assets/fonts"
mkdir -p "$shadow_fonts"
for weight in Light Regular Medium SemiBold; do
    install -m 0644 "$fonts/Geist-$weight.ttf" "$fonts/Pretendard-$weight.otf" "$shadow_fonts/"
done
for face in Regular Bold Italic BoldItalic; do
    install -m 0644 "$fonts/GeistMono-$face.ttf" "$shadow_fonts/"
done
unset VESSEL_UPDATE_KEY VESSEL_UPDATE_CHANNEL VESSEL_UPDATE_FEED VESSEL_UPDATE_FEED_FILE VESSEL_UPDATE_SECRET
export CARGO_TARGET_DIR="$scratch/target" VESSEL_BUILD_LABEL="$label" MACOSX_DEPLOYMENT_TARGET=15.0
(
    cd "$source/spikes/native"
    cargo --config "$scratch/apple-patch.toml" build --locked --offline --release \
        --package vessel-app --bin vessel-app --features paseo-desktop
)
binary="$CARGO_TARGET_DIR/release/vessel-app"
[[ "$(lipo -archs "$binary")" == arm64 ]] ||
    { echo "the Metal diagnostic binary must be arm64" >&2; exit 1; }

ditto -x -k "$ordinary/$bundle_name" "$scratch/bundle"
bundle="$scratch/bundle/Vessel GPUI.app"
codesign --verify --strict "$bundle"
install -m 0755 "$binary" "$bundle/Contents/MacOS/vessel-gpui"
codesign --force --sign - "$bundle"
codesign --verify --strict "$bundle"
(
    cd "$scratch/artifacts"
    ditto -c -k --sequesterRsrc --keepParent "$bundle" "$bundle_name"
    printf 'source_commit=%s\nbuild_label=%s\nvariant=metal-diagnostic\n' "$source_commit" "$label" >build.txt
    printf 'ordinary_manifest_sha256=%s\n' "$ordinary_manifest" >>build.txt
    printf 'apple_registry_sha256=%s\n' "$(shasum -a 256 "$archive" | cut -d ' ' -f 1)" >>build.txt
    printf 'apple_overlay_sha256=%s\n' "$(shasum -a 256 "$here/metal-diagnostic/renderer.patch" | cut -d ' ' -f 1)" >>build.txt
    shasum -a 256 "$bundle_name" build.txt >SHA256SUMS
    shasum -a 256 -c SHA256SUMS
)
mkdir "$output"
mv "$scratch/artifacts/"* "$output/"
