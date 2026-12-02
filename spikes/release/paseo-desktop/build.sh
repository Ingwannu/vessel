#!/usr/bin/env bash
# Assemble the requested Vessel 1 desktop packages from one clean commit.
set -euo pipefail

if [[ $# != 2 || ! "$1" =~ ^[0-9]+\.[0-9]+\.[0-9]+(\.[0-9]+)?$ ]]; then
    echo "usage: $0 MAJOR.MINOR.PATCH[.REVISION] NEW_OUTPUT_DIRECTORY" >&2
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

target_set="${VESSEL_GPUI_TARGETS:-both}"
linux_webview="${VESSEL_GPUI_LINUX_WEBVIEW:-0}"
case "$linux_webview" in
    0) ;;
    1)
        [[ "$target_set" == linux-x64 ]] ||
            { echo "the opt-in WebView package requires VESSEL_GPUI_TARGETS=linux-x64" >&2; exit 2; }
        ;;
    *) echo "VESSEL_GPUI_LINUX_WEBVIEW must be 0 or 1" >&2; exit 2 ;;
esac
targets=(linux-x64)
programs=(dpkg-deb dpkg-shlibdeps readelf resvg)
case "$target_set" in
    both)
        targets+=(windows-x64)
        programs+=(llvm-readobj llvm-rc x86_64-w64-mingw32-objdump makensis zip convert wine)
        : "${VESSEL_TOOLS_DIR:?set VESSEL_TOOLS_DIR to the existing native Windows release tools directory}"
        VESSEL_TOOLS_DIR="$(cd "$VESSEL_TOOLS_DIR" && pwd)"
        export VESSEL_TOOLS_DIR
        export PATH="$VESSEL_TOOLS_DIR/bin:$PATH"
        for required in bin/cargo-xwin bin/resvg fxc/fxc.exe fxc/d3dcompiler_47.dll; do
            [[ -f "$VESSEL_TOOLS_DIR/$required" ]] ||
                { echo "missing $required under VESSEL_TOOLS_DIR" >&2; exit 2; }
        done
        ;;
    linux-x64)
        # Reuse the shared rasterizer when available without consulting the
        # Windows SDK, compiler or Wine prefix.
        if [[ -n "${VESSEL_TOOLS_DIR:-}" && -d "$VESSEL_TOOLS_DIR/bin" ]]; then
            tools_bin="$(cd "$VESSEL_TOOLS_DIR/bin" && pwd)"
            export PATH="$tools_bin:$PATH"
        fi
        unset VESSEL_TOOLS_DIR
        ;;
    *)
        echo "VESSEL_GPUI_TARGETS must be both or linux-x64" >&2
        exit 2
        ;;
esac
if [[ "$linux_webview" == 1 ]]; then
    programs+=(pkg-config)
fi
for program in "${programs[@]}"; do
    command -v "$program" >/dev/null || { echo "$program is required" >&2; exit 2; }
done

if [[ "$linux_webview" == 1 ]]; then
    pkg-config --exists 'gtk+-3.0 >= 3.24' 'webkit2gtk-4.1 >= 2.42' ||
        { echo "install GTK3 and WebKitGTK 4.1 development packages for the WebView variant" >&2; exit 2; }
fi

commit="$(git -C "$repo" rev-parse HEAD)"
git -C "$repo" diff --quiet HEAD -- ||
    { echo "build from a clean tracked checkout" >&2; exit 2; }
scratch="$(mktemp -d)"
partial=""
cleanup() {
    rm -rf -- "$scratch"
    if [[ -n "$partial" ]]; then rm -rf -- "$partial"; fi
}
trap cleanup EXIT
partial="$(mktemp -d "$parent/.vessel-gpui.XXXXXXXX")"

# The old release script already owns target setup, MSVC CRT, FXC, GUI
# resources, icon generation and font notices. Use only its compile step.
(cd "$repo/web" && npm ci --no-audit --no-fund)
"$repo/spikes/native/scripts/fonts.sh" "$scratch/fonts"
VESSEL_APP_WORKSPACE="$repo/spikes/native" VESSEL_APP_PACKAGE=vessel-app \
    VESSEL_APP_BIN=vessel-app VESSEL_PACKAGE_NODE=0 VESSEL_UPDATE_KEY_FILE=none \
    "$here/../build.sh" "$label" "${targets[@]}" --compile-only "$scratch/compile" --commit "$commit" --paseo-desktop
compiled="$scratch/compile"
(
    cd "$compiled"
    sha256sum --quiet --strict -c SHA256SUMS
    grep -Fxq "commit=$commit" compile.txt
    grep -Fxq "targets=${targets[*]}" compile.txt
    grep -Fxq "app_variant=paseo-desktop" compile.txt
    grep -Fxq "package_node=0" compile.txt
    grep -Fxq "update_key=" compile.txt
)
printf 'source_commit=%s\nbuild_label=%s\n' "$commit" "$label" >"$partial/build.txt"

package_linux() {
    local stage="$scratch/deb" doc="usr/share/doc/vessel-gpui" size
    local elf
    elf="$(LC_ALL=C readelf -h "$compiled/linux-x64/vessel-app")"
    [[ "$elf" == *"Advanced Micro Devices X86-64"* ]] ||
        { echo "the Linux binary must be amd64" >&2; return 1; }

    local dependencies helper
    local -a dependency_objects=("$compiled/linux-x64/vessel-app")
    if [[ "$linux_webview" == 1 ]]; then
        helper="$scratch/vessel-gpui-webview"
        "$here/../paseo-webview/build.sh" "$helper"
        elf="$(LC_ALL=C readelf -h "$helper")"
        [[ "$elf" == *"Advanced Micro Devices X86-64"* ]] ||
            { echo "the Linux WebView helper must be amd64" >&2; return 1; }
        dependency_objects+=("$helper")
        {
            printf 'linux_webview=1\n'
            printf 'gtk3=%s\n' "$(pkg-config --modversion gtk+-3.0)"
            printf 'webkitgtk=%s\n' "$(pkg-config --modversion webkit2gtk-4.1)"
            printf 'webview_helper_sha256=%s\n' "$(sha256sum < "$helper" | cut -d ' ' -f 1)"
        } >>"$partial/build.txt"
        install -d -m 0755 "$stage/usr/libexec" "$stage/usr/libexec/vessel-gpui"
        install -m 0755 "$helper" "$stage/usr/libexec/vessel-gpui/vessel-gpui-webview"
    fi
    mkdir "$scratch/debian"
    cat >"$scratch/debian/control" <<'CONTROL'
Source: vessel-gpui
Section: devel
Priority: optional
Maintainer: Ingwannu <ingwannu@teamwicked.me>

Package: vessel-gpui
Architecture: any
Description: Vessel GPUI desktop
CONTROL
    # Infer linked runtime libraries from the packaged ELF files.
    # Vulkan is loaded at runtime and is named separately in deb-control.in.
    dependencies="$(cd "$scratch" && dpkg-shlibdeps -O "${dependency_objects[@]}")"
    [[ "$dependencies" == shlibs:Depends=* && "$dependencies" != shlibs:Depends= ]] ||
        { echo "could not derive Linux package dependencies" >&2; return 1; }
    dependencies="${dependencies#shlibs:Depends=}"
    if [[ "$linux_webview" == 1 ]]; then
        # These tools are spawned by the Linux WebKit sandbox, not ELF-linked.
        dependencies="$dependencies, bubblewrap, xdg-dbus-proxy"
    fi
    mkdir -p "$stage/DEBIAN" "$stage/$doc/licenses"
    stage_webview_profile "$stage"

    install -D -m 0755 "$compiled/linux-x64/vessel-app" "$stage/usr/bin/vessel-gpui"
    install -D -m 0644 "$here/vessel-gpui.desktop" "$stage/usr/share/applications/vessel-gpui.desktop"
    for size in 16 24 32 48 64 128 256 512; do
        install -D -m 0644 "$compiled/icons/tile-$size.png" \
            "$stage/usr/share/icons/hicolor/${size}x${size}/apps/vessel-gpui.png"
    done
    install -D -m 0644 "$repo/LICENSE.md" "$stage/$doc/copyright"
    install -m 0644 "$here/README.txt" "$partial/build.txt" "$stage/$doc/"
    install -m 0644 "$compiled"/licenses/*.txt "$stage/$doc/licenses/"
    sed -e "s/{VERSION}/$label/g" -e "s/{DEPENDS}/$dependencies/g" "$here/deb-control.in" >"$stage/DEBIAN/control"
    chmod -R a+rX "$stage" # Use standard readable package modes regardless of the build account umask.
    dpkg-deb --root-owner-group --build "$stage" "$partial/vessel-gpui_${label}_amd64.deb"
}

stage_webview_profile() {
    local stage=$1 profile=/etc/apparmor.d/vessel-gpui-webview src="$here/../paseo-webview"
    if [[ "$linux_webview" == 1 ]]; then
        install -D -m 0644 "$src/vessel-gpui-webview.apparmor" "$stage$profile"
        install -m 0755 "$src/deb-postinst" "$stage/DEBIAN/postinst"
        install -m 0755 "$src/deb-postrm" "$stage/DEBIAN/postrm"
        printf '%s\n' "$profile" > "$stage/DEBIAN/conffiles"
    else
        # Both variants have the same package identity. Remove a previously
        # shipped WebView conffile when switching back to the ordinary DEB.
        printf 'remove-on-upgrade %s\n' "$profile" > "$stage/DEBIAN/conffiles"
    fi
}

package_windows() {
    local stage="$scratch/windows/Vessel GPUI" exe="$compiled/windows-x64/vessel-app.exe"
    local metadata
    metadata="$(llvm-readobj --file-headers --coff-resources "$exe")"
    [[ "$metadata" == *"IMAGE_FILE_MACHINE_AMD64"* && "$metadata" == *"IMAGE_SUBSYSTEM_WINDOWS_GUI"* ]] ||
        { echo "the Windows binary must be an x64 GUI executable" >&2; return 1; }
    mkdir -p "$stage/licenses"
    install -m 0755 "$exe" "$stage/vessel-gpui.exe"
    install -m 0644 "$repo/LICENSE.md" "$here/README.txt" "$partial/build.txt" "$stage/"
    install -m 0644 "$compiled"/licenses/*.txt "$stage/licenses/"
    (cd "$scratch/windows" && TZ=UTC zip -q -X -r "$partial/Vessel-GPUI-$label-windows-x64.zip" 'Vessel GPUI')
    # Emit an exact uninstall list so foreign files in the install directory survive.
    local license
    for license in "$stage"/licenses/*.txt; do
        printf 'Delete "$INSTDIR\\licenses\\%s"\n' "${license##*/}"
    done >"$scratch/installed-licenses.nsh"
    makensis -V2 -DLABEL="$label" -DSTAGE="$stage" -DICONS="$compiled/icons" \
        -DLICENSE_LIST="$scratch/installed-licenses.nsh" \
        -DOUTFILE="$partial/Vessel-GPUI-$label-windows-x64-setup.exe" "$here/installer.nsi"
}

package_linux
artifacts=("./vessel-gpui_${label}_amd64.deb")
if [[ "$target_set" == both ]]; then
    package_windows
    artifacts+=("./Vessel-GPUI-$label-windows-x64.zip" "./Vessel-GPUI-$label-windows-x64-setup.exe")
fi
(
    cd "$partial"
    sha256sum -- "${artifacts[@]}" ./build.txt >SHA256SUMS
    sha256sum --quiet --strict -c SHA256SUMS
)
# A single rename exposes the complete set, with no overwrite on a competing run.
mv -T --no-clobber -- "$partial" "$output"
[[ ! -d "$partial" ]] || { echo "output already exists: $output" >&2; exit 2; }
partial=""
printf 'Packaged %s (%s) under %s\n' "$label" "$commit" "$output"
