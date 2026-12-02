"""Publish only bounded, fixed-column results to the workflow summary."""

import json
import os
from pathlib import Path
import re
import sys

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


def main():
    path = Path(sys.argv[1])
    route = sys.argv[2] if len(sys.argv) > 2 else None
    if not path.is_file():
        report = {}
    else:
        with path.open("rb") as stream:
            report = json.loads(stream.read(16_385))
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
    capabilities = report.get("capabilities", {})
    for key, title in (("screenCapture", "macOS screen capture"), ("pointerInput", "macOS native pointer input")):
        if key in capabilities:
            status = "Available" if capabilities[key] is True else "Unavailable"
            lines.append(f"| {title} | {status} |")
    if route in ("direct", "shortcut"):
        bound = "Passed" if "windows_shortcut_target_verified" in stages else "Unverified"
        lines.append(f"| Start menu target matches the manifest-verified installed executable | {bound} |")
        for key, title in (("windowsFixtureElevated", "Windows fixture token"),
                           ("windowsAppElevated", "Windows package token"),
                           ("windowsPortableElevated", "Windows portable executable token")):
            if key in capabilities:
                status = "Elevated" if capabilities[key] is True else "Unelevated"
                lines.append(f"| {title} | {status} |")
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
    lines.extend(["", "The ordinary suite leaves cold and warm URI navigation pending the URI-enabled source."])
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
