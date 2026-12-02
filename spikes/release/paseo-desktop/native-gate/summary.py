"""Publish only bounded, fixed-column results to the workflow summary."""

import hashlib
import json
import os
from pathlib import Path
import re
import sys

from desktop import WINDOWS_OCR_FAILURES
from macos_frame_log import (FRAME_RECEIPT, FRAME_STAGES, METAL_COHORTS, METAL_STAGES, RENDER_ERROR_CATEGORIES,
                             SHADOW_PROVENANCE, SHADOW_RECEIPT)
from macos_metal_reference import FAILURES as METAL_REFERENCE_FAILURES, PHASE_FLAGS, PHASES, SETUP_FLAGS

WITNESSES = {
    "package_installed": "Package installed and registration verified",
    "ordinary_process_launch": "Installed executable reached the native foreground",
    "ordinary_authenticated_launch": "Installed app displays the authenticated fixture project",
    "ordinary_project_click": "Native pointer input opens the fixture project's workspace",
    "portable_authenticated_launch": "Windows portable executable also displays the fixture project",
    "cold_uri": "OS URI opens the cold fixture agent",
    "warm_uri": "OS URI reaches the existing foreground window",
    "ordinary_reopen": "Relaunch returns to the existing window",
}

FRAME_LIMITS = {
    "pixelWidth": 32768, "pixelHeight": 32768, "pointWidth": 32768, "pointHeight": 32768,
    "scaleXPercent": 2000, "scaleYPercent": 2000, "colorBuckets": 2304,
    "lumaRange": 255, "opaquePercent": 100,
}


def bounded_frame(sample):
    if not isinstance(sample, dict):
        return {}
    return {key: value for key, limit in FRAME_LIMITS.items()
            if type(value := sample.get(key)) is int and 0 <= value <= limit}


def bounded_metal_reference(sample):
    phases = sample.get("phases", {})
    result = {key: sample.get(key) is True for key in (*SETUP_FLAGS, "alternatingCaptured")}
    result["phases"] = {}
    for phase, _color in PHASES:
        actual = phases.get(phase)
        if not isinstance(actual, dict):
            continue
        observed = {key: actual.get(key) is True for key in PHASE_FLAGS}
        if actual.get("capturedColor") in ("red", "blue", "other"):
            observed["capturedColor"] = actual["capturedColor"]
        if actual.get("failure") in METAL_REFERENCE_FAILURES:
            observed["failure"] = actual["failure"]
        result["phases"][phase] = observed
    if sample.get("failure") in METAL_REFERENCE_FAILURES:
        result["failure"] = sample["failure"]
    return result


def macos_visual_summary(capabilities):
    details = {key: value for key in ("metalDevice", "metalHeadless", "metalLowPower", "metalUnifiedMemory")
               if type(value := capabilities.get(key)) is bool}
    app_frame = bounded_frame(capabilities.get("appFrame"))
    if app_frame:
        details["appFrame"] = app_frame
    comparison = capabilities.get("appRegionComparison")
    if isinstance(comparison, dict):
        observed = {"sameForeground": comparison.get("sameForeground") is True,
                    "clickConfirmed": comparison.get("clickConfirmed") is True}
        for key in ("window", "screen"):
            sample = comparison.get(key)
            if isinstance(sample, dict):
                observed[key] = {"frame": bounded_frame(sample.get("frame")),
                                 "recognizedText": sample.get("recognizedText") is True,
                                 "projectVisible": sample.get("projectVisible") is True}
        failure = comparison.get("failure")
        if failure in ("macos_region_comparison", "macos_region_window_changed", "macos_region_integral_bounds",
                       "macos_region_outside_main_display", "macos_region_png", "macos_region_display_scale"):
            observed["failure"] = failure
        details["appRegionComparison"] = observed
    reference = capabilities.get("captureReference")
    if isinstance(reference, dict):
        details["captureReference"] = {key: reference.get(key) is True
                                       for key in ("launchServicesDispatched", "processReported",
                                                   "processKnownToWorkspace", "windowPresent", "foregroundWindow",
                                                   "stableCapture", "recognizedText", "labelRecognized",
                                                   "buttonRecognized", "recognizedControls", "processClosed")}
        reference_frame = bounded_frame(reference.get("frame"))
        if reference_frame:
            details["captureReference"]["frame"] = reference_frame
        failure = reference.get("failure")
        if failure in ("macos_capture_reference", "macos_reference_invalid_pid",
                       "macos_reference_process_unverified", "macos_reference_controls_unverified"):
            details["captureReference"]["failure"] = failure
        cleanup = reference.get("cleanupFailure")
        if cleanup in ("macos_reference_cleanup", "macos_reference_process_close", "macos_window_owner_changed"):
            details["captureReference"]["cleanupFailure"] = cleanup
    metal_reference = capabilities.get("metalReference")
    if isinstance(metal_reference, dict):
        details["metalReference"] = bounded_metal_reference(metal_reference)
    for key, expected in (("hardwareFailure", "macos_hardware_probe"),
                          ("appFrameFailure", "macos_app_frame_sample")):
        if capabilities.get(key) == expected:
            details[key] = expected
    return details


def read_bound_diagnostic(path, filename, ordinary_receipt):
    receipt = path.with_name(filename)
    if not receipt.is_file() or receipt.is_symlink():
        return None
    try:
        with receipt.open("rb") as stream:
            content = stream.read(16_385)
        if len(content) > 16_384:
            return None
        diagnostic = json.loads(content)
    except (OSError, ValueError):
        return None
    if (not isinstance(diagnostic, dict)
            or diagnostic.get("ordinaryReceiptSha256") != hashlib.sha256(ordinary_receipt).hexdigest()):
        return None
    return diagnostic


def bounded_renderer(diagnostic):
    renderer = diagnostic.get("rendererErrors", {})
    categories = renderer.get("categories", {})
    return {"bridgeReady": renderer.get("bridgeReady") is True,
            "categories": {key: categories.get(key) is True for key in RENDER_ERROR_CATEGORIES}}


def macos_frame_summary(path, ordinary_receipt):
    diagnostic = read_bound_diagnostic(path, FRAME_RECEIPT, ordinary_receipt)
    if diagnostic is None:
        return None
    stages = diagnostic.get("stages")
    if not isinstance(stages, dict):
        return None
    return {
        "stages": {key: stages.get(key) is True for key in FRAME_STAGES},
        "rendererErrors": bounded_renderer(diagnostic),
    }


def macos_shadow_summary(path, ordinary_receipt, ordinary, expected_shadow):
    if not re.fullmatch(r"[a-f0-9]{64}", expected_shadow or ""):
        return None
    diagnostic = read_bound_diagnostic(path, SHADOW_RECEIPT, ordinary_receipt)
    if diagnostic is None:
        return None
    metadata = diagnostic.get("metadata", {})
    ordinary_manifest = ordinary.get("manifestSha256")
    if (diagnostic.get("sourceCommit") != ordinary.get("artifactCommit")
            or diagnostic.get("shadowManifestSha256") != expected_shadow or expected_shadow == ordinary_manifest
            or metadata.get("ordinary_manifest_sha256") != ordinary_manifest
            or any(metadata.get(key) != value for key, value in SHADOW_PROVENANCE.items())):
        return None
    frames = diagnostic.get("metalStages", {})
    cpu = diagnostic.get("frameStages", {})
    cleanup = diagnostic.get("cleanup", {})
    return {"ordinaryManifestSha256": ordinary_manifest, "shadowManifestSha256": expected_shadow,
            "appleRegistrySha256": SHADOW_PROVENANCE["apple_registry_sha256"],
            "appleOverlaySha256": SHADOW_PROVENANCE["apple_overlay_sha256"],
            "cpuFrameStages": {key: cpu.get(key) is True for key in FRAME_STAGES},
            "rendererErrors": bounded_renderer(diagnostic),
            "metalStages": {frame: {key: frames.get(frame, {}).get(key) is True for key in METAL_STAGES}
                            for frame in METAL_COHORTS},
            "cleanup": {key: cleanup.get(key) is True for key in ("desktopClosed", "removed", "daemonCleaned")}}


def main():
    path = Path(sys.argv[1])
    route = sys.argv[2] if len(sys.argv) > 2 else None
    ordinary_receipt = b""
    if not path.is_file():
        report = {}
    else:
        with path.open("rb") as stream:
            ordinary_receipt = stream.read(16_385)
        report = json.loads(ordinary_receipt)
        if not isinstance(report, dict):
            report = {}
    if route is not None and report.get("windowsRoute") != route:
        report = {}
    stages = report.get("stages", {})
    title = {"direct": "Windows direct installed launch",
             "shortcut": "Windows Start menu shortcut"}.get(route, "Installed Vessel GPUI")
    lines = [f"## {title}", "", "| Witness | Status |", "| --- | --- |"]
    for key, title in WITNESSES.items():
        if route == "shortcut" and key == "portable_authenticated_launch":
            continue
        seen = stages.get(key)
        result = "Passed" if isinstance(seen, dict) else "Unverified"
        lines.append(f"| {title} | {result} |")
    lines.append("| Credential-free fixture client was refused | "
                 + ("Passed |" if report.get("unauthenticatedClientRejected") is True else "Unverified |"))
    lines.append("| Authenticated SDK read back the named fixture project | "
                 + ("Passed |" if report.get("fixtureProjectListed") is True else "Unverified |"))
    diagnostics = report.get("daemonObservation", {})
    for key, title in (("nonSdkHello", "Daemon accepted a non-SDK loopback hello during app exercise"),
                       ("nonSdkProjectList", "Daemon counted a project-list request beyond the SDK read")):
        status = "Observed" if diagnostics.get(key) is True else "Unverified"
        lines.append(f"| {title} | {status} |")
    visual = report.get("ordinaryVisual", {})
    for key, title in (
        ("foregroundWindow", "Native foreground window present"),
        ("stableCapture", "Foreground window stable during capture"),
        ("recognizedText", "Text recognized in a stable capture"),
        ("fixtureIdentity", "Fixture daemon identity recognized"),
        ("emptyProjectList", "Empty project list recognized"),
    ):
        observed = "Observed" if visual.get(key) is True else "Unverified"
        lines.append(f"| {title} | {observed} |")
    connection = visual.get("lastConnectionLabel")
    if connection in ("Connected", "Connecting", "Reconnecting", "Disconnected"):
        lines.append(f"| Last recognized app connection status | {connection} |")
    for key, title in (("desktopClosed", "Observed desktop processes closed"), ("removed", "Package removed"),
                       ("daemonCleaned", "Daemon exited and released its listener")):
        status = "Passed" if report.get(key) is True else "Unverified or failed"
        lines.append(f"| {title} | {status} |")
    listener = report.get("listenerState")
    if listener in ("refused", "listening", "timeout", "socket_error"):
        lines.append(f"| Listener probe at cleanup | `{listener}` |")
    exclusive = report.get("listenerBind")
    if exclusive in ("bound", "address_in_use", "access_denied", "socket_error"):
        lines.append(f"| Winsock exclusive bind at cleanup | `{exclusive}` |")
    capabilities = report.get("capabilities", {})
    for key, title in (("screenCapture", "macOS screen capture"), ("pointerInput", "macOS native pointer input")):
        if key in capabilities:
            status = "Available" if capabilities[key] is True else "Unavailable"
            lines.append(f"| {title} | {status} |")
    visual_details = macos_visual_summary(capabilities) if report.get("platform") == "darwin" else {}
    if "metalDevice" in visual_details:
        status = "Present" if visual_details["metalDevice"] else "Unavailable"
        lines.append(f"| macOS default Metal device | {status} |")
    if "captureReference" in visual_details:
        status = "Observed" if visual_details["captureReference"]["recognizedControls"] else "Unverified"
        lines.append(f"| Same-login AppKit reference controls recognized | {status} |")
    if "metalReference" in visual_details:
        metal = visual_details["metalReference"]
        observed = "Observed" if metal["alternatingCaptured"] else "Unverified"
        lines.append(f"| Same-display CAMetalLayer red-blue-red captured | {observed} |")
    if "appRegionComparison" in visual_details:
        region = visual_details["appRegionComparison"]
        match = "Passed" if region["sameForeground"] else "Unverified"
        click = "Passed" if region["clickConfirmed"] else "Unverified"
        lines.append(f"| Window and screen region matched the same foreground window | {match} |")
        lines.append(f"| Actual project click verified on screen region | {click} |")
    if route in ("direct", "shortcut"):
        if capabilities.get("windowsWarmVisualStable") is True:
            lines.append("| Warm capture and OCR kept the foreground at sample boundaries | Observed |")
        retry = capabilities.get("windowsOcrRetry")
        if isinstance(retry, dict):
            stage, reason = retry.get("stage"), retry.get("reason")
            if stage in (*WITNESSES, "ordinary_pointer_attempt", "ordinary_workspace_after_click",
                         "warm_uri_content", "ordinary_reopen_content") and reason in WINDOWS_OCR_FAILURES:
                lines.append(f"| One Windows OCR retry | `{stage}` / `{reason}` |")
        bound = "Passed" if "windows_shortcut_target_verified" in stages else "Unverified"
        lines.append(f"| Start menu target matches the manifest-verified installed executable | {bound} |")
        for key, title in (("windowsFixtureToken", "Windows fixture"), ("windowsAppToken", "Windows package"),
                           ("windowsPortableToken", "Windows portable executable")):
            token = capabilities.get(key)
            if isinstance(token, dict) and type(token.get("elevated")) is bool and type(token.get("adminMember")) is bool:
                elevation = "Elevated" if token["elevated"] else "Unelevated"
                membership = "Active" if token["adminMember"] else "Inactive"
                lines.append(f"| {title} TokenElevation | {elevation} |")
                lines.append(f"| {title} Administrators membership | {membership} |")
        if route == "direct":
            standard = "Passed" if report.get("standardUserVerified") is True else "Unverified or failed"
            lines.append(f"| Standard-user Windows verification | {standard} |")
    for key, title in (("failure", "Failed checkpoint"), ("launchFailure", "Failed launch checkpoint"),
                       ("desktopClosedFailure", "Desktop cleanup failure"),
                       ("removedFailure", "Package removal failure"),
                       ("daemonCleanedFailure", "Daemon cleanup failure")):
        value = report.get(key)
        if isinstance(value, str) and re.fullmatch(r"[a-z_]{1,72}", value):
            lines.append(f"| {title} | `{value}` |")
    if visual_details:
        lines.extend(["", "```json", json.dumps(visual_details, sort_keys=True), "```"])
    if report.get("platform") == "darwin" and report.get("failure") == "ordinary_authenticated_launch":
        frame_stages = macos_frame_summary(path, ordinary_receipt)
        if frame_stages is not None:
            lines.extend(["", "### macOS opt-in frame stages", "", "```json",
                          json.dumps(frame_stages["stages"]), "```",
                          "", "### macOS opt-in renderer errors", "", "```json",
                          json.dumps(frame_stages["rendererErrors"], sort_keys=True), "```"])
        shadow = macos_shadow_summary(path, ordinary_receipt, report, os.environ.get("VESSEL_SHADOW_MANIFEST"))
        if shadow is not None:
            lines.extend(["", "### macOS separate Metal diagnostic bundle", "", "```json",
                          json.dumps(shadow, sort_keys=True), "```"])
    if report.get("suite") == "ordinary":
        lines.extend(["", "This route verifies ordinary launch. The OS-handler route exercises cold and warm links."])
    for key, label in (("artifactCommit", "Desktop source"), ("daemonCommit", "Daemon source"),
                       ("manifestSha256", "Package checksum manifest")):
        value = report.get(key, "")
        if isinstance(value, str) and re.fullmatch(r"[a-f0-9]{40}|[a-f0-9]{64}", value):
            lines.append(f"- {label} `{value}`")
    summary = "\n".join(lines) + "\n"
    with Path(os.environ["GITHUB_STEP_SUMMARY"]).open("a", encoding="utf-8") as out:
        out.write(summary)
    print(summary, end="")


if __name__ == "__main__":
    main()
