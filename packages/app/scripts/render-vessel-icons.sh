#!/usr/bin/env bash
# Renders the app's and the desktop app's icons, favicons and splash image from the Vessel mark.
#
# Why a script: Expo, the web manifest, the favicon hook, Electron and electron-builder read
# committed image files, so the icons have to live in the tree, but they are derived files.
# Re-run this after the mark changes instead of editing images by hand.
# Needs rsvg-convert (librsvg), ImageMagick `convert` and python3.
#
# Look (Rust Vessel repo, docs/design/brand/README.md): app icons and favicons are the mark
# in white on a tile of the brand colour; Android's adaptive foreground and the notification
# icon are the white mark alone. Tile corners, desktop margins and the favicon status dots
# keep Paseo's proportions. The desktop dev-build icon inverts the colours so a dev window is
# told apart from an installed Vessel.
set -euo pipefail

app_dir="$(cd "$(dirname "$0")/.." && pwd)"
images="$app_dir/assets/images"
public="$app_dir/public"
desktop="$app_dir/../desktop/assets"
mark="$images/vessel-mark.svg"
brand="#1a5868"
white="#ffffff"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

# Path elements of the mark, without their colour (the caller's <svg> sets it).
mark_paths="$(sed -n 's/.*\(<path [^>]*>\).*/\1/p' "$mark" | sed 's/ fill="currentColor"//')"

# tile <out.svg> <size> <margin> <tile colour> <mark colour> [dot colour]
# In a 700 box: a rounded tile inset by <margin>, the mark at 6/7 of the tile, and an optional
# status dot in the corner.
tile() {
  local out="$1" size="$2" margin="$3" bg="$4" fg="$5" dot="${6:-}"
  local side=$((700 - 2 * margin))
  local rx=$((156 * side / 700)) box=$((600 * side / 700))
  local at=$((350 - box / 2))
  {
    echo "<svg width=\"$size\" height=\"$size\" viewBox=\"0 0 700 700\" fill=\"none\" xmlns=\"http://www.w3.org/2000/svg\">"
    echo "<rect x=\"$margin\" y=\"$margin\" width=\"$side\" height=\"$side\" rx=\"$rx\" fill=\"$bg\"/>"
    echo "<svg x=\"$at\" y=\"$at\" width=\"$box\" height=\"$box\" viewBox=\"170 170 1660 1660\" fill=\"$fg\">$mark_paths</svg>"
    if [[ -n "$dot" ]]; then
      echo "<circle cx=\"570\" cy=\"570\" r=\"130\" fill=\"$dot\"/>"
    fi
    echo "</svg>"
  } >"$out"
}

# bare <out.svg> <inset>: white mark on transparent, inset in a 1000 box.
bare() {
  local out="$1" inset="$2" box=$((1000 - 2 * $2))
  {
    echo "<svg viewBox=\"0 0 1000 1000\" fill=\"none\" xmlns=\"http://www.w3.org/2000/svg\">"
    echo "<svg x=\"$inset\" y=\"$inset\" width=\"$box\" height=\"$box\" viewBox=\"170 170 1660 1660\" fill=\"$white\">$mark_paths</svg>"
    echo "</svg>"
  } >"$out"
}

png() {
  rsvg-convert -w "$2" -h "$2" "$1" -o "$3"
}

# --- App (Expo, web) -----------------------------------------------------------------------

# Favicon sources stay next to the PNGs the favicon hook loads. Dark and light are the
# same image; the hook keeps both names.
for scheme in dark light; do
  tile "$images/favicon-$scheme.svg" 48 0 "$brand" "$white"
  tile "$images/favicon-$scheme-running.svg" 48 0 "$brand" "$white" "#3b82f6"
  tile "$images/favicon-$scheme-attention.svg" 48 0 "$brand" "$white" "#22c55e"
  for state in "" -running -attention; do
    png "$images/favicon-$scheme$state.svg" 48 "$images/favicon-$scheme$state.png"
  done
done
cp "$images/favicon-dark.png" "$images/favicon.png"

tile "$work/app.svg" 48 0 "$brand" "$white"
png "$work/app.svg" 1024 "$images/icon.png"
png "$work/app.svg" 200 "$images/splash-icon.png"
png "$work/app.svg" 180 "$public/apple-touch-icon.png"
png "$work/app.svg" 192 "$public/pwa-icon-192.png"
png "$work/app.svg" 512 "$public/pwa-icon-512.png"

# Adaptive icons crop to a circle of 61% of the canvas: the mark spans about 47%.
bare "$work/foreground.svg" 237
png "$work/foreground.svg" 1024 "$images/android-icon-foreground.png"
bare "$work/notification.svg" 83
png "$work/notification.svg" 96 "$images/notification-icon.png"

# --- Desktop (Electron window, taskbar, dock, notifications, installers) -------------------

# Paseo's desktop icons leave about 6% of transparent margin around the tile.
tile "$work/desktop.svg" 48 41 "$brand" "$white"
tile "$work/desktop-dev.svg" 48 41 "$white" "$brand"
png "$work/desktop.svg" 512 "$desktop/icon.png"
png "$work/desktop-dev.svg" 1024 "$desktop/icon-dev.png"
png "$work/desktop.svg" 32 "$desktop/32x32.png"
png "$work/desktop.svg" 64 "$desktop/64x64.png"
png "$work/desktop.svg" 128 "$desktop/128x128.png"
png "$work/desktop.svg" 256 "$desktop/128x128@2x.png"

for size in 16 24 32 48 64 128 256 512 1024; do
  png "$work/desktop.svg" "$size" "$work/desktop-$size.png"
done

# Windows: one .ico with the sizes Paseo's carried.
convert "$work"/desktop-{16,24,32,48,64,256}.png "$desktop/icon.ico"

# macOS: PNG entries for 32 px and up, plus the classic RLE RGB + 8-bit mask entries for 16
# and 32 px that older Finder versions read. No iconutil off a Mac, so the file is put
# together here.
for size in 16 32; do
  convert "$work/desktop-$size.png" -depth 8 "rgba:$work/desktop-$size.rgba"
done
python3 -I - "$work" "$desktop/icon.icns" <<'PY'
import struct, sys
work, out = sys.argv[1], sys.argv[2]

def packbits(data):
    """Apple's icns RLE: runs of 3-130 equal bytes, literals of 1-128 bytes."""
    out, i, n = bytearray(), 0, len(data)
    while i < n:
        j = i
        while j < n and j - i < 130 and data[j] == data[i]:
            j += 1
        if j - i >= 3:
            out += bytes([0x80 + j - i - 3, data[i]])
            i = j
            continue
        start = i
        while i < n and i - start < 128:
            if i + 2 < n and data[i] == data[i + 1] == data[i + 2]:
                break
            i += 1
        out.append(i - start - 1)
        out += data[start:i]
    return bytes(out)

def classic(size):
    rgba = open(f"{work}/desktop-{size}.rgba", "rb").read()
    rgb = b"".join(packbits(rgba[c::4]) for c in range(3))
    return rgb, rgba[3::4]

def png(size):
    return open(f"{work}/desktop-{size}.png", "rb").read()

is32, s8mk = classic(16)
il32, l8mk = classic(32)
entries = [
    (b"is32", is32), (b"s8mk", s8mk), (b"il32", il32), (b"l8mk", l8mk),
    (b"ic11", png(32)), (b"ic12", png(64)), (b"ic07", png(128)), (b"ic13", png(256)),
    (b"ic08", png(256)), (b"ic14", png(512)), (b"ic09", png(512)), (b"ic10", png(1024)),
]
body = b"".join(kind + struct.pack(">I", len(data) + 8) + data for kind, data in entries)
open(out, "wb").write(b"icns" + struct.pack(">I", len(body) + 8) + body)
PY
