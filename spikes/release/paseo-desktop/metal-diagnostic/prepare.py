"""Verify existing package inputs and prepare only the private overlay."""

import hashlib
import json
from pathlib import Path
import re
import subprocess
import sys
import tarfile
import tomllib

APPLE_SHA256 = "e97cd068d8134b4e073321b946491760aa1e4511e486084a92e73b9174bff78a"
OVERLAY_SHA256 = "28d290fc9b0169a7f31b3e9dd50358692d71d6cabe5d832b964e2bdded6ca6ed"
APPLE_PACKAGE = "gpui-pre-apple-0.3.10"
PACKAGE_PIN = (
    'name = "gpui-pre-apple"\n'
    'version = "0.3.10"\n'
    'source = "registry+https://github.com/rust-lang/crates.io-index"\n'
    f'checksum = "{APPLE_SHA256}"\n'
)


def require(condition, category):
    if not condition:
        raise SystemExit(category)


def sha256(path):
    require(path.is_file() and not path.is_symlink(), "invalid_metal_diagnostic_input")
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def verify_ordinary(directory, source, expected_manifest):
    manifest = directory / "SHA256SUMS"
    require(sha256(manifest) == expected_manifest, "ordinary_manifest_mismatch")
    entries = {}
    for line in manifest.read_text(encoding="ascii").splitlines():
        match = re.fullmatch(r"([a-f0-9]{64})  (build\.txt|Vessel-GPUI-[0-9.]+-macos-arm64\.zip)", line)
        require(match is not None and match[2] not in entries, "ordinary_manifest_invalid")
        entries[match[2]] = match[1]
    metadata = directory / "build.txt"
    require(sha256(metadata) == entries.get("build.txt"), "ordinary_metadata_mismatch")
    match = re.fullmatch(
        r"source_commit=([a-f0-9]{40})\nbuild_label=([0-9]+\.[0-9]+\.[0-9]+)\n",
        metadata.read_text(encoding="ascii"),
    )
    require(match is not None and match[1] == source, "ordinary_source_mismatch")
    label = match[2]
    bundle = f"Vessel-GPUI-{label}-macos-arm64.zip"
    require(set(entries) == {"build.txt", bundle}, "ordinary_manifest_invalid")
    require(sha256(directory / bundle) == entries[bundle], "ordinary_bundle_mismatch")
    return label


def prepare_overlay(archive, patch, lock, scratch):
    require(sha256(archive) == APPLE_SHA256, "apple_registry_checksum_mismatch")
    require(sha256(patch) == OVERLAY_SHA256, "apple_overlay_checksum_mismatch")
    with tarfile.open(archive, mode="r:gz") as crate:
        crate.extractall(scratch, filter="data")
    package = scratch / APPLE_PACKAGE
    manifest = tomllib.loads((package / "Cargo.toml").read_text(encoding="utf-8"))
    require(manifest["package"]["name"] == "gpui-pre-apple"
            and manifest["package"]["version"] == "0.3.10", "apple_archive_identity")
    with patch.open("rb") as source:
        subprocess.run(["patch", "-F", "0", "-p1"], cwd=package, stdin=source, check=True)
    text = lock.read_text(encoding="utf-8")
    require(text.count(PACKAGE_PIN) == 1, "apple_lock_pin_mismatch")
    # A Cargo path patch has no registry source/checksum. All other resolution
    # remains locked, including the exact GPUI core and macOS platform crates.
    lock.write_text(
        text.replace(PACKAGE_PIN, 'name = "gpui-pre-apple"\nversion = "0.3.10"\n', 1),
        encoding="utf-8",
    )
    (scratch / "apple-patch.toml").write_text(
        "[patch.crates-io.gpui-pre-apple]\n"
        f"path = {json.dumps(str(package.resolve()))}\n",
        encoding="utf-8",
    )


def main():
    command, *arguments = sys.argv[1:]
    if command == "verify-ordinary":
        directory, source, expected_manifest = arguments
        print(verify_ordinary(Path(directory), source, expected_manifest))
    elif command == "prepare-overlay":
        prepare_overlay(*(Path(path).resolve() for path in arguments))
    else:
        raise SystemExit("invalid_metal_diagnostic_command")


if __name__ == "__main__":
    main()
