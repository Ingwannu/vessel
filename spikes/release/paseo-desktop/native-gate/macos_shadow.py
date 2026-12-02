#!/usr/bin/env python3
"""Admit a separately hashed Metal diagnostic after an ordinary GUI failure."""

import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess
import sys

from desktop import Failure, Mac, require
from macos_frame_log import FRAME_RECEIPT, FRAME_STAGES, METAL_COHORTS, METAL_STAGES, SHADOW_PROVENANCE, SHADOW_RECEIPT
from smoke import PIN, SHA, diagnosed, exercise_macos_frames, macos_frame_probe_needed, select_artifacts


def read_receipt(path):
    require(path.is_file() and not path.is_symlink(), "macos_shadow_receipt_missing")
    with path.open("rb") as stream:
        body = stream.read(16_385)
    require(len(body) <= 16_384, "macos_shadow_receipt_size")
    data = json.loads(body)
    require(isinstance(data, dict), "macos_shadow_receipt_format")
    return body, data


def verify_ordinary(inputs, commit, manifest):
    body, ordinary = read_receipt(inputs / "receipt.json")
    require(ordinary.get("platform") == "darwin" and ordinary.get("artifactCommit") == commit
            and ordinary.get("manifestSha256") == manifest and ordinary.get("daemonCommit") == PIN,
            "macos_shadow_ordinary_provenance")
    require(ordinary.get("passed") is False and macos_frame_probe_needed(ordinary), "macos_shadow_not_needed")
    digest = hashlib.sha256(body).hexdigest()
    _, frame = read_receipt(inputs / FRAME_RECEIPT)
    require(frame.get("ordinaryReceiptSha256") == digest, "macos_shadow_frame_provenance")
    require(all(frame.get("cleanup", {}).get(key) is True
                for key in ("desktopClosed", "removed", "daemonCleaned")), "macos_shadow_frame_cleanup")
    artifacts, _ = select_artifacts(inputs / "packages", commit, manifest, False)
    label = artifacts["zip"].name.removeprefix("Vessel-GPUI-").removesuffix("-macos-arm64.zip")
    return digest, label


def observe(args, ordinary_digest, label):
    require(args.shadow_packages is not None and re.fullmatch(r"[a-f0-9]{64}", args.shadow_manifest or ""),
            "macos_shadow_manifest")
    require(args.shadow_manifest != args.ordinary_manifest
            and args.shadow_packages.resolve() != (args.inputs / "packages").resolve(), "macos_shadow_separate_bundle")
    metadata = {**SHADOW_PROVENANCE, "build_label": label, "ordinary_manifest_sha256": args.ordinary_manifest}
    artifacts, _ = select_artifacts(args.shadow_packages, args.commit, args.shadow_manifest, False,
                                    expected_metadata=metadata)
    output = args.inputs / SHADOW_RECEIPT
    require(not output.exists() and not output.is_symlink(), "macos_shadow_receipt_exists")
    receipt = {"ordinaryReceiptSha256": ordinary_digest, "sourceCommit": args.commit,
               "shadowManifestSha256": args.shadow_manifest, "metadata": metadata}
    frames = {cohort: set() for cohort in METAL_COHORTS}
    stages, renderer, cleanup = set(), {"bridgeReady": False, "categories": {}}, {}
    try:
        diagnosed("macos_shadow_observation_failed", exercise_macos_frames,
                  Mac(), args.inputs, artifacts, stages, renderer, cleanup, frames)
    except Failure as error:
        receipt["failure"] = str(error)
    receipt["metalStages"] = {cohort: {key: key in frames[cohort] for key in METAL_STAGES} for cohort in METAL_COHORTS}
    receipt["frameStages"] = {key: key in stages for key in FRAME_STAGES}
    receipt["rendererErrors"] = renderer
    receipt["cleanup"] = cleanup
    with output.open("x", encoding="ascii") as stream:
        stream.write(json.dumps(receipt, indent=2) + "\n")
    require(all(cleanup.get(key) is True for key in ("desktopClosed", "removed", "daemonCleaned")),
            "macos_shadow_cleanup_failed")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("mode", choices=["eligible", "observe"])
    parser.add_argument("--inputs", type=Path, required=True)
    parser.add_argument("--commit", required=True)
    parser.add_argument("--ordinary-manifest", required=True)
    parser.add_argument("--shadow-packages", type=Path)
    parser.add_argument("--shadow-manifest")
    args = parser.parse_args()
    try:
        require(sys.platform == "darwin" and SHA.fullmatch(args.commit)
                and re.fullmatch(r"[a-f0-9]{64}", args.ordinary_manifest), "macos_shadow_inputs")
        digest, label = verify_ordinary(args.inputs, args.commit, args.ordinary_manifest)
        if args.mode == "observe":
            observe(args, digest, label)
    except Failure as error:
        if args.mode == "observe":
            print(f"Metal diagnostic fixture failed: {error}", file=sys.stderr)
        return 1
    except (OSError, ValueError, TypeError, KeyError, subprocess.SubprocessError):
        if args.mode == "observe":
            print("Metal diagnostic fixture failed: macos_shadow_io", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
