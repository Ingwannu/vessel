"""Keep package/platform observations separate from source-build UI evidence."""

import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess

from desktop import GateError, output
from fixtures import child_env, stop, launch


def digest(path):
    with path.open("rb") as content:
        return hashlib.file_digest(content, "sha256").hexdigest()


def electron_source(scenario):
    root = scenario.fork
    package = json.loads((root / "package.json").read_text())
    desktop = json.loads((root / "packages/desktop/package.json").read_text())
    builder = (root / "packages/desktop/electron-builder.yml").read_text()
    release = (root / ".github/workflows/desktop-release.yml").read_text()
    if not (
        "--workspace=@getpaseo/desktop" in package["scripts"]["build:desktop"]
        and desktop["main"] == "dist/main.js"
        and "electron-builder" in desktop["scripts"]["build"]
        and "executableName: vessel-app" in builder
        and "npm run build:desktop" in release
        and "vessel-gpui" not in builder
        and "vessel-gpui" not in release
    ):
        raise GateError("electron_default_source_selection")
    return "pinned_release_workflow_selects_fork_electron_builder"


def electron_runtime(scenario):
    release = Path(os.environ["GATE_ELECTRON_RELEASE"]).resolve()
    images = list(release.glob("*.AppImage"))
    if len(images) != 1:
        raise GateError("electron_appimage_artifact")
    # The fork's own smoke checks the packaged renderer, preload, daemon identity,
    # terminal and CLI. A source graph or package filename alone cannot pass it.
    env = child_env(scenario.scratch / "electron-home")
    env["PASEO_DESKTOP_SMOKE_ARTIFACT_DIR"] = str(scenario.private / "electron-smoke")
    process = launch(
        ["node", str(scenario.fork / "scripts/vessel/smoke-appimage.cjs"), str(release)],
        scenario.fork, env, scenario.private / "electron-smoke.log",
    )
    try:
        if process.wait(timeout=660) != 0:
            raise GateError("electron_packaged_smoke")
    finally:
        stop(process)
    return "fork_packaged_appimage_smoke_passed;sha256=" + digest(images[0])


def linux_package(scenario):
    deb = Path(os.environ["GATE_GPUI_DEB"]).resolve()
    package = output(["dpkg-deb", "-f", str(deb), "Package"]).strip()
    if package != "vessel-gpui":
        raise GateError("gpui_deb_package_identity")
    extracted = scenario.scratch / "gpui-install"
    output(["dpkg-deb", "-x", str(deb), str(extracted)])
    entry = extracted / "usr/share/applications/vessel-gpui.desktop"
    binary = extracted / "usr/bin/vessel-gpui"
    lines = entry.read_text().splitlines()
    if not (binary.is_file() and os.access(binary, os.X_OK)
            and any(line in ("Exec=vessel-gpui", "Exec=vessel-gpui %u") for line in lines)
            and all("x-scheme-handler/vessel-app" not in line for line in lines)):
        raise GateError("gpui_deb_desktop_entry")
    if scenario.daemon.process is None:
        scenario.daemon.start()
    stop(scenario.app)
    ui = scenario.open_app(binary, "gpui-linux-package")
    scenario.desktop = ui
    ui.visible("Connected", "gpui_package_connected", region="header")
    ui.visible(scenario.manager_host["serverId"], "gpui_package_identity", region="header")
    ui.nav("Projects")
    ui.visible("Gate Project", "gpui_package_project", region="content")
    return f"deb_sha256={digest(deb)};" + ";".join(ui.receipts)


def linux_cold_deep_link(scenario):
    fixture = json.loads((scenario.daemon.root / "manifest.json").read_text())
    binary = scenario.scratch / "gpui-install/usr/bin/vessel-gpui"
    uri = f"vessel-gpui://h/{scenario.manager_host['serverId']}/agent/{fixture['agentId']}"
    stop(scenario.app)
    ui = scenario.open_app(binary, "gpui-linux-cold-uri", uri)
    ui.visible("Gate Dialogue", "linux_cold_uri_agent", region="content")
    ui.visible("Gate History Prompt", "linux_cold_uri_timeline", region="content")
    return ";".join(ui.receipts)


def checked(ledger, surface, action):
    try:
        ledger.packages[surface] = ("witnessed", action())
    except (GateError, OSError, KeyError, ValueError, subprocess.SubprocessError) as error:
        detail = str(error) if isinstance(error, GateError) else type(error).__name__
        ledger.packages[surface] = ("failed", detail)
    ledger.save()


def check_electron(scenario):
    ledger = scenario.ledger
    checked(ledger, "electron-source", lambda: electron_source(scenario))
    if os.environ.get("GATE_ELECTRON_RELEASE"):
        checked(ledger, "electron-linux-appimage", lambda: electron_runtime(scenario))
    else:
        reason = ("electron_build_failed" if os.environ.get("GATE_BUILD_ELECTRON") == "1"
                  else "artifact_not_supplied")
        status = "failed" if reason == "electron_build_failed" else "pending"
        ledger.packages["electron-linux-appimage"] = (status, reason)


def run_packaging(scenario):
    ledger = scenario.ledger
    if os.environ.get("GATE_GPUI_DEB"):
        ledger.attempt(17, lambda: linux_package(scenario))
        ledger.packages["gpui-linux-deb-extracted"] = ledger.rows[17]
        if ledger.rows[17][0] == "witnessed":
            checked(ledger, "gpui-linux-cold-uri-argv", lambda: linux_cold_deep_link(scenario))
    else:
        ledger.rows[17] = ("pending", "gpui_deb_not_supplied")
        ledger.packages["gpui-linux-deb-extracted"] = ledger.rows[17]
    ledger.save()
