#!/usr/bin/env python3
"""Run immutable desktop packages in a disposable real GUI login."""

import argparse
import errno
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import secrets
import shutil
import signal
import socket
import subprocess
import struct
import sys
import tempfile
import time

from desktop import Failure, HERE, Mac, WINDOWS_OCR_FAILURES, Window, Windows, require, run
from macos_frame_log import (FRAME_DIAGNOSTICS_ENV, FRAME_RECEIPT, FRAME_STAGES, METAL_DIAGNOSTICS_ENV,
                             RENDER_ERRORS_ENV, collect_log)
from macos_metal_reference import FAILURES as METAL_REFERENCE_FAILURES, PHASES, PHASE_FLAGS, SETUP_FLAGS, read_state

PIN = "7d74ecb74dc4502b90ad11a9c3a97d4ab9db2302"
PORT = 7767
PROJECT_MARKER = "Vessel Fixture Project"
WORKSPACE_MARKER = "Vessel Fixture Workshop"
SHA = re.compile(r"[a-f0-9]{40}")
CLIENT_ID = re.compile(r"[a-f0-9]{8}(?:-[a-f0-9]{4}){3}-[a-f0-9]{12}")
DAEMON_DIAGNOSTIC_LIMIT = 4 * 1024 * 1024


def diagnosed(stage, operation, *args):
    try:
        return operation(*args)
    except Failure:
        raise
    except (OSError, ValueError, TypeError, KeyError, subprocess.SubprocessError):
        # As the fixture may contain synthetic credentials, never emit commands,
        # raw diagnostics or stdout as a substitute for a specific stage.
        raise Failure(stage) from None


def wait_for(probe, failure, seconds=35):
    deadline = time.monotonic() + seconds
    while time.monotonic() < deadline:
        result = probe()
        if result:
            return result
        time.sleep(0.4)
    raise Failure(failure)


def select_artifacts(packages, commit, manifest_digest, windows, *, expected_metadata=None):
    checksum_file = packages / "SHA256SUMS"
    require(checksum_file.is_file() and not checksum_file.is_symlink(),
            "artifact_checksum_manifest_missing")
    manifest = checksum_file.read_bytes()
    require(hashlib.sha256(manifest).hexdigest() == manifest_digest,
            "artifact_checksum_manifest_mismatch")
    metadata = {}
    metadata_file = packages / "build.txt"
    require(metadata_file.is_file() and not metadata_file.is_symlink(), "artifact_file_missing")
    for line in metadata_file.read_text(encoding="ascii").splitlines():
        key, value = line.split("=", 1)
        require(key not in metadata, "artifact_metadata_duplicate")
        metadata[key] = value
    require(metadata.get("source_commit") == commit, "artifact_commit_mismatch")
    if expected_metadata is None:
        require("variant" not in metadata, "artifact_diagnostic_variant")
    else:
        require(metadata == {"source_commit": commit, **expected_metadata}, "artifact_diagnostic_provenance")
    label = metadata.get("build_label", "")
    require(re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+(?:\.[0-9]+)?", label),
            "artifact_label")
    names = ({"setup": f"Vessel-GPUI-{label}-windows-x64-setup.exe",
              "zip": f"Vessel-GPUI-{label}-windows-x64.zip"} if windows else
             {"zip": f"Vessel-GPUI-{label}-macos-arm64.zip"})
    sums = {}
    for line in manifest.decode("ascii").splitlines():
        digest, name = line.split(maxsplit=1)
        name = name.removeprefix("*").removeprefix("./")
        require(name not in sums and re.fullmatch(r"[a-f0-9]{64}", digest),
                "artifact_checksum_manifest")
        sums[name] = digest
    for name in ("build.txt", *names.values()):
        path = packages / name
        require(path.is_file() and not path.is_symlink(), "artifact_file_missing")
        with path.open("rb") as stream:
            require(hashlib.file_digest(stream, "sha256").hexdigest() == sums.get(name),
                    "artifact_checksum_mismatch")
    return {key: packages / name for key, name in names.items()}, {name: sums[name] for name in names.values()}


def private_environment(scratch, home):
    profile = scratch / "daemon profile"
    profile.mkdir()
    keep = ("PATH", "SystemRoot", "SYSTEMDRIVE", "COMSPEC", "PATHEXT", "WINDIR")
    env = {key: os.environ[key] for key in keep if key in os.environ}
    for key, relative in {
        "HOME": ".", "USERPROFILE": ".", "APPDATA": "roaming", "LOCALAPPDATA": "local",
        "XDG_CONFIG_HOME": "config", "XDG_DATA_HOME": "data", "XDG_CACHE_HOME": "cache",
        "XDG_STATE_HOME": "state", "TMP": "tmp", "TEMP": "tmp", "TMPDIR": "tmp",
    }.items():
        folder = profile / relative
        folder.mkdir(exist_ok=True)
        env[key] = str(folder)
    env.update({
        "CI": "true",
        "GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": os.devnull,
        "GIT_TERMINAL_PROMPT": "0", "VESSEL_APP_HOME": str(home),
        "PASEO_NODE_ENV": "development", "PASEO_SERVER_ID": "srv_vessel_desktop_fixture",
        "PASEO_LISTEN": f"127.0.0.1:{PORT}", "PASEO_RELAY_ENABLED": "false",
        "PASEO_LOG_CONSOLE_LEVEL": "info", "PASEO_LOG_CONSOLE_FORMAT": "json",
        "PASEO_SERVICE_PROXY_ENABLED": "false", "PASEO_WEB_UI_ENABLED": "false",
        "PASEO_DICTATION_ENABLED": "0", "PASEO_VOICE_MODE_ENABLED": "0",
        "PASEO_LOCAL_SPEECH_AUTO_DOWNLOAD": "0",
    })
    return env


class Daemon:
    def __init__(self, checkout, scratch):
        self.checkout = checkout
        self.home = Path.home() / ".vessel-app"
        require(not self.home.exists() and not self.home.is_symlink(), "daemon_home_not_fresh")
        self.env = private_environment(scratch, self.home)
        self.cli = checkout / "packages/cli/dist/index.js"
        self.proc = None
        self.launch_attempted = False
        self.log = scratch / "daemon-private.log"
        self.listener_state = None
        self.listener_bind = None

    def start(self):
        require(run(["git", "-C", self.checkout, "rev-parse", "HEAD"], capture=True)
                .decode().strip() == PIN, "daemon_checkout_pin")
        run(["git", "-C", self.checkout, "diff", "--quiet", "HEAD", "--"])
        require(self.cli.is_file(), "daemon_cli_not_built")
        # An existing endpoint belongs to someone else; fail before touching the home.
        with socket.socket() as port:
            if hasattr(socket, "SO_EXCLUSIVEADDRUSE"):
                port.setsockopt(socket.SOL_SOCKET, socket.SO_EXCLUSIVEADDRUSE, 1)
            port.bind(("127.0.0.1", PORT))
        self.home.mkdir(mode=0o700)
        self.launch_attempted = True
        with self.log.open("xb") as log:
            self.proc = subprocess.Popen(
                ["node", self.cli, "daemon", "run", "--home", self.home],
                cwd=self.checkout, env={**self.env, "PASEO_PASSWORD": secrets.token_urlsafe(32)},
                stdin=subprocess.DEVNULL, stdout=log, stderr=log,
                start_new_session=sys.platform != "win32",
                creationflags=subprocess.CREATE_NO_WINDOW if sys.platform == "win32" else 0,
            )
        wait_for(self.ready, "daemon_listen_readiness", 45)

    def ready(self):
        require(self.proc.poll() is None, "daemon_exited_before_ready")
        try:
            info = json.loads((self.home / "paseo.pid").read_bytes())
            return (info.get("listen") == "127.0.0.1:7767"
                    and (self.home / "server-id").is_file()
                    and (self.home / "local-credential").is_file())
        except (FileNotFoundError, json.JSONDecodeError):
            return False

    def seed(self, scratch):
        repo = scratch / "fixture-repository"
        repo.mkdir()
        (repo / "fixture.txt").write_text("Private desktop package fixture\n", encoding="utf-8")
        git = ["git", "-C", repo]
        run([*git, "init", "-q", "-b", "main"], env=self.env)
        run([*git, "add", "fixture.txt"], env=self.env)
        run([*git, "-c", "user.name=Vessel Gate", "-c", "user.email=gate@example.invalid",
             "commit", "-qm", "Seed package fixture"], env=self.env)
        manifest = scratch / "fixture.json"
        run(["node", HERE / "fixture.mjs", self.checkout, self.home, repo, manifest, PROJECT_MARKER],
            cwd=self.checkout, env=self.env, timeout=65)
        return json.loads(manifest.read_bytes())

    def close(self):
        if not self.launch_attempted:
            return False
        if self.proc is not None and self.proc.poll() is None:
            try:
                run(["node", self.cli, "daemon", "stop", "--home", self.home, "--json"],
                    cwd=self.checkout, env=self.env, timeout=23)
                self.proc.wait(timeout=8)
            except (OSError, subprocess.SubprocessError):
                if self.proc.poll() is None:
                    if sys.platform == "win32":
                        run(["taskkill.exe", "/PID", str(self.proc.pid), "/T", "/F"], timeout=12)
                    else:
                        os.killpg(self.proc.pid, signal.SIGKILL)
                    self.proc.wait(timeout=10)
        require(not (self.home / "paseo.pid").exists(), "daemon_fixture_lock_remains")
        wait_for(self.listener_closed, "daemon_fixture_listener_unverified", 14)
        if self.home.is_dir() and not self.home.is_symlink():
            shutil.rmtree(self.home)
        return True

    def listener_closed(self):
        self.listener_state = listener_state()
        if sys.platform == "win32":
            self.listener_bind = exclusive_listener_state()
            return self.listener_bind == "bound" and self.listener_state != "listening"
        return self.listener_state == "refused"


def listener_state():
    with socket.socket() as probe:
        probe.settimeout(0.5)
        try:
            probe.connect(("127.0.0.1", PORT))
        except ConnectionRefusedError:
            return "refused"
        except TimeoutError:
            return "timeout"
        except OSError as error:
            if error.errno == errno.ECONNREFUSED or getattr(error, "winerror", None) == 10061:
                return "refused"
            return "socket_error"
    return "listening"


def exclusive_listener_state():
    # An isolated Windows login can time out on connect without a listener.
    # Reacquiring the exact endpoint independently verifies it can be reused.
    try:
        with socket.socket() as probe:
            probe.setsockopt(socket.SOL_SOCKET, socket.SO_EXCLUSIVEADDRUSE, 1)
            probe.bind(("127.0.0.1", PORT))
            probe.listen(1)
    except OSError as error:
        if error.errno == errno.EADDRINUSE or getattr(error, "winerror", None) == 10048:
            return "address_in_use"
        if error.errno == errno.EACCES or getattr(error, "winerror", None) == 10013:
            return "access_denied"
        return "socket_error"
    return "bound"


def daemon_observations(log, sdk_client_ids, launch_ms, cleanup_ms):
    # Match the pinned daemon's normal structured events. The entire file is
    # runner-private. Only these booleans can reach the public summary.
    try:
        with log.open("rb") as stream:
            content = stream.read(DAEMON_DIAGNOSTIC_LIMIT + 1)
    except OSError:
        return {}
    if len(content) > DAEMON_DIAGNOSTIC_LIMIT:
        return {}
    accepted = False
    project_lists = 0
    for line in content.splitlines():
        try:
            item = json.loads(line)
        except (UnicodeError, ValueError):
            continue
        if not isinstance(item, dict):
            continue
        if item.get("msg") == "Client connected via hello":
            client, timestamp = item.get("clientId"), item.get("time")
            if (isinstance(client, str) and CLIENT_ID.fullmatch(client)
                    and client not in sdk_client_ids and isinstance(timestamp, int)
                    and launch_ms <= timestamp <= cleanup_ms and item.get("peer") == "loopback"
                    and item.get("host") == f"127.0.0.1:{PORT}"):
                accepted = True
        if item.get("msg") == "ws_runtime_metrics":
            counts = item.get("inboundSessionRequestTypesTop")
            if isinstance(counts, list):
                for count in counts:
                    if (isinstance(count, list) and len(count) == 2 and count[0] == "project.list.request"
                            and type(count[1]) is int and count[1] > 0):
                        project_lists += count[1]
    # Only the seeding SDK and the installed apps read projects. One explicit
    # SDK read precedes app launch. Cleanup's CLI sends only the shutdown RPC.
    return {"nonSdkHello": accepted, "nonSdkProjectList": accepted and project_lists > 1}


def normalize(value):
    return re.sub(r"[^a-z0-9]+", "", value.casefold())


class Gate:
    def __init__(self, desktop, scratch, suite, windows_route, macos_region_comparison=False):
        self.desktop = desktop
        self.scratch = scratch
        self.suite = suite
        self.windows_route = windows_route
        self.macos_region_comparison = macos_region_comparison
        self.windows = []
        self.evidence = {}
        self.capabilities = {}
        self.ordinary_visual = {}
        self.ordinary_sample = None

    def foreground(self, executable, expected_pid=None):
        observed = diagnosed("native_foreground_probe", self.desktop.foreground)
        if (observed is None or observed.executable.resolve() != executable.resolve()
                or (expected_pid is not None and observed.pid != expected_pid)):
            return None
        if not any(window.pid == observed.pid for window in self.windows):
            self.windows.append(observed)
        elif observed.handle:
            self.windows = [window if window.pid != observed.pid else observed
                            for window in self.windows]
        return observed

    def launch_installed(self):
        pid = None
        if isinstance(self.desktop, Windows) and self.windows_route == "direct":
            pid = diagnosed("installed_windows_direct_launch", self.desktop.launch_direct, self.desktop.exe)
        else:
            diagnosed("installed_os_launch", self.desktop.launch)
        window = wait_for(lambda: self.foreground(self.desktop.exe, pid), "installed_app_not_foreground")
        self.evidence["ordinary_process_launch"] = {
            "pid": window.pid, "window": window.handle,
        }
        if isinstance(self.desktop, Windows):
            self.verify_windows_token(window, "windowsAppToken")
        return window

    def verify_windows_token(self, window, key):
        token = diagnosed("windows_app_token_unverified", self.desktop.window_token, window)
        self.capabilities[key] = token
        require(not token["adminMember"] or self.desktop.allow_elevated_diagnostics,
                "windows_app_has_administrator_membership")

    def observe(self, executable, marker, stage, *, click=False, absent_before_click=None,
                fixture_server=None, expected_pid=None, token_key=None, region_window=None):
        frame = self.scratch / "sample.png"
        capture = self.desktop.screenshot if region_window is None else self.desktop.screenshot_region
        windows = isinstance(self.desktop, Windows)
        retried_ocr = False

        def sample():
            nonlocal retried_ocr
            window = self.foreground(executable, expected_pid)
            if window is None or not window.handle:
                return None
            if region_window is not None and window != region_window:
                return None
            if fixture_server is not None:
                self.ordinary_visual["foregroundWindow"] = True
            frame.unlink(missing_ok=True)
            diagnosed("native_window_capture", capture, window, frame)
            if windows and diagnosed("native_foreground_probe", self.desktop.foreground) != window:
                return None
            try:
                lines = diagnosed("native_ocr", self.desktop.ocr, frame)
            except Failure as error:
                if not windows or retried_ocr or str(error) not in WINDOWS_OCR_FAILURES:
                    raise
                # One failed helper must not cancel the bounded observation.
                # Obtain a fresh frame and foreground witness on the retry.
                retried_ocr = True
                self.capabilities["windowsOcrRetry"] = {"stage": stage, "reason": str(error)}
                return None
            point = label_position(lines, marker)
            after = diagnosed("native_foreground_probe", self.desktop.foreground)
            if after != window:
                return None
            if windows and stage == "warm_uri_content":
                self.capabilities["windowsWarmVisualStable"] = True
            if fixture_server is not None:
                self.record_ordinary_visual(lines, fixture_server)
                if isinstance(self.desktop, Mac) and region_window is None:
                    saved = self.scratch / "last-stable-app.png"
                    frame.replace(saved)
                    self.ordinary_sample = (window, saved)
            if not point:
                return None
            if absent_before_click:
                require(not label_position(lines, absent_before_click),
                        "workspace_already_visible_before_click")
            return window, point

        window, point = wait_for(sample, stage)
        if token_key is not None:
            self.verify_windows_token(window, token_key)
        if click:
            with frame.open("rb") as png:
                header = png.read(24)
            require(header.startswith(b"\x89PNG\r\n\x1a\n"), "desktop_frame_format")
            if region_window is not None:
                current = diagnosed("native_foreground_probe", self.desktop.foreground)
                require(current == region_window, "macos_region_window_changed")
            diagnosed("native_pointer_input", self.desktop.click, window, point,
                      struct.unpack(">II", header[16:24]))
        self.evidence[stage] = {"pid": window.pid, "window": window.handle, "shown": marker}
        return window

    def compare_macos_region(self):
        window, _ = self.ordinary_sample
        comparison = {}
        self.capabilities["appRegionComparison"] = comparison

        def capture_pair():
            for key, capture in (("window", self.desktop.screenshot), ("screen", self.desktop.screenshot_region)):
                frame = self.scratch / f"comparison-{key}.png"
                require(self.desktop.foreground() == window, "macos_region_window_changed")
                display = capture(window, frame)
                require(self.desktop.foreground() == window, "macos_region_window_changed")
                if key == "screen":
                    comparison["displayId"] = display
                # Record each stable sample independently so an unavailable
                # second capture cannot erase evidence from the first.
                observed = {"frame": self.desktop.frame_sample(window, frame)}
                comparison[key] = observed
                lines = self.desktop.ocr(frame)
                observed["recognizedText"] = bool(lines)
                observed["projectVisible"] = label_position(lines, PROJECT_MARKER) is not None
            require(self.desktop.foreground() == window, "macos_region_window_changed")
            comparison["sameForeground"] = True

        try:
            diagnosed("macos_region_comparison", capture_pair)
        except Failure as error:
            comparison["failure"] = str(error)
            return None
        if comparison["screen"]["projectVisible"]:
            return window
        return None

    def record_ordinary_visual(self, lines, fixture_server):
        # Store fixed observations only. The frame may show host or path text.
        visual = self.ordinary_visual
        visual["stableCapture"] = True
        if lines:
            visual["recognizedText"] = True
        if label_position(lines, fixture_server):
            visual["fixtureIdentity"] = True
        if label_position(lines, "No projects on this host"):
            visual["emptyProjectList"] = True
        for status in ("Connected", "Connecting", "Reconnecting", "Disconnected"):
            if label_position(lines, status, exact=True):
                visual["lastConnectionLabel"] = status
                break

    def macos_diagnostics(self, cleanup_ok=False):
        try:
            self.capabilities.update(diagnosed("macos_hardware_probe", self.desktop.hardware))
        except Failure as error:
            self.capabilities["hardwareFailure"] = str(error)
        if self.ordinary_sample is not None:
            try:
                self.capabilities["appFrame"] = diagnosed("macos_app_frame_sample", self.desktop.frame_sample,
                                                           *self.ordinary_sample)
            except Failure as error:
                self.capabilities["appFrameFailure"] = str(error)
        metal = cleanup_ok and macos_project_missing_in_both(self.capabilities.get("appRegionComparison", {}))
        if self.capabilities.get("screenCapture") is True and (metal or not self.ordinary_visual.get("recognizedText")):
            reference = {}
            self.capabilities["captureReference"] = reference
            try:
                diagnosed("macos_capture_reference", self.macos_reference, reference, metal)
            except Failure as error:
                reference["failure"] = str(error)

    def macos_reference(self, reference, metal=False):
        metal_dir = None
        if metal:
            metal_dir = self.scratch / "metal-reference"
            metal_dir.mkdir(mode=0o700)
        binary, pid_file = self.desktop.launch_reference(self.scratch, metal_dir)
        reference["launchServicesDispatched"] = True
        frame = self.scratch / "capture-reference.png"

        def started_pid():
            try:
                value = pid_file.read_text(encoding="ascii")
            except FileNotFoundError:
                return None
            require(re.fullmatch(r"[1-9][0-9]{0,9}", value), "macos_reference_invalid_pid")
            return int(value)

        pid = wait_for(started_pid, "macos_reference_process_unverified", 8)
        reference["processReported"] = True

        def sample():
            window = self.desktop.window_for_pid(pid)
            if window is None or window.pid != pid or window.executable.resolve() != binary.resolve():
                return False
            reference["processKnownToWorkspace"] = True
            if not window.handle:
                return False
            reference["windowPresent"] = True
            if self.desktop.foreground() == window:
                reference["foregroundWindow"] = True
            frame.unlink(missing_ok=True)
            self.desktop.screenshot(window, frame)
            lines = self.desktop.ocr(frame)
            if window != self.desktop.window_for_pid(pid):
                return False
            reference["stableCapture"] = True
            reference["frame"] = self.desktop.frame_sample(window, frame)
            if lines:
                reference["recognizedText"] = True
            label_seen = label_position(lines, "Vessel Capture Reference") is not None
            button_seen = label_position(lines, "Reference Button") is not None
            reference["labelRecognized"] = label_seen
            reference["buttonRecognized"] = button_seen
            if label_seen and button_seen:
                reference["recognizedControls"] = True
                return window
            return False

        try:
            window = wait_for(sample, "macos_reference_controls_unverified", 12)
            if metal_dir is not None:
                result = {"phases": {}}
                self.capabilities["metalReference"] = result
                try:
                    diagnosed("metal_reference_capture", self.macos_metal_reference, metal_dir, window, result)
                except Failure as error:
                    result["failure"] = str(error)
        finally:
            def close_reference():
                if self.desktop.alive(pid):
                    self.desktop.post_close(Window(pid, 0, binary))
                    wait_for(lambda: not self.desktop.alive(pid), "macos_reference_process_close", 5)

            try:
                diagnosed("macos_reference_cleanup", close_reference)
                reference["processClosed"] = True
            except Failure as error:
                reference["cleanupFailure"] = str(error)

    def macos_metal_reference(self, directory, window, result):
        setup = wait_for(lambda: read_state(directory / "setup.json"), "metal_reference_setup_wait", 4)
        result.update({key: setup.get(key) is True for key in SETUP_FLAGS})
        display = self.capabilities["appRegionComparison"].get("displayId")
        result["sameMainDisplay"] = (result["sameMainDisplay"] and type(display) is int
                                     and setup.get("displayId") == display)
        require(all(result[key] for key in SETUP_FLAGS), "metal_reference_setup_unavailable")
        points = setup.get("samplePoints")
        require(isinstance(points, list) and len(points) == 3
                and all(isinstance(point, list) and len(point) == 2
                        and all(type(value) in (int, float) for value in point) for point in points),
                "metal_reference_sample_points")
        for phase, expected in PHASES:
            report = {}
            result["phases"][phase] = report
            self.macos_metal_phase(directory, window, points, display, phase, expected, report)
        result["alternatingCaptured"] = all(report.get("stableColor") is True for report in result["phases"].values())

    def macos_metal_phase(self, directory, window, points, display, phase, expected, report):
        (directory / f"{phase}.request").touch(mode=0o600, exist_ok=False)
        state_file = directory / f"{phase}.json"
        frame = self.scratch / "metal-reference.png"
        consecutive = 0

        def sample():
            nonlocal consecutive
            phase_state = read_state(state_file) or {}
            report.update({key: phase_state[key] is True for key in PHASE_FLAGS if key in phase_state})
            failure = phase_state.get("failure")
            if failure in METAL_REFERENCE_FAILURES:
                report["failure"] = failure
                return True
            if report.get("commandCommitted") and not report.get("stableColor"):
                frame.unlink(missing_ok=True)
                require(self.desktop.screenshot_region(window, frame) == display, "metal_reference_display_changed")
                color = self.desktop.metal_sample(window, frame, points)
                report["capturedColor"] = color
                consecutive = consecutive + 1 if color == expected else 0
                if consecutive >= 2:
                    report["stableColor"] = True
            return all(report.get(key) is True for key in ("commandCompleted", "drawablePresented", "stableColor"))

        try:
            diagnosed("metal_reference_capture", wait_for, sample, "metal_reference_phase_wait", 5)
        except Failure as error:
            report["failure"] = str(error)

    def focus_other(self, window):
        self.desktop.distract(self.scratch)
        wait_for(lambda: foreground_other(self.desktop, window), "desktop_focus_witness", 12)

    def close(self, window):
        if self.desktop.alive(window.pid):
            self.desktop.post_close(window)
            wait_for(lambda: not self.desktop.alive(window.pid), "app_window_close", 15)
        self.windows = [seen for seen in self.windows if seen.pid != window.pid]

    def cleanup(self):
        observed = bool(self.windows) or "ordinary_process_launch" in self.evidence
        try:
            for window in self.windows.copy():
                self.close(window)
        finally:
            self.desktop.cleanup()
        return observed

    def scenarios(self, portable, fixture, installed_window):
        if isinstance(self.desktop, Mac):
            require(self.capabilities.get("screenCapture") is True, "macos_screen_capture_unavailable")
        region_window = None
        try:
            self.observe(self.desktop.exe, PROJECT_MARKER, "ordinary_authenticated_launch",
                         fixture_server=fixture["serverId"], expected_pid=installed_window.pid)
        except Failure as error:
            if (not isinstance(self.desktop, Mac) or not self.macos_region_comparison
                    or str(error) != "ordinary_authenticated_launch" or self.ordinary_sample is None):
                raise
            region_window = self.compare_macos_region()
            window_pair = self.capabilities["appRegionComparison"].get("window", {})
            if region_window is None and not window_pair.get("projectVisible"):
                raise
            self.observe(self.desktop.exe, PROJECT_MARKER, "ordinary_authenticated_launch",
                         fixture_server=fixture["serverId"], expected_pid=installed_window.pid,
                         region_window=region_window)
        if isinstance(self.desktop, Mac):
            require(self.capabilities.get("pointerInput") is True, "macos_pointer_input_unavailable")
        ordinary = self.observe(self.desktop.exe, PROJECT_MARKER, "ordinary_pointer_attempt",
                                click=True, absent_before_click=WORKSPACE_MARKER,
                                expected_pid=installed_window.pid, region_window=region_window)
        selected = self.observe(self.desktop.exe, WORKSPACE_MARKER, "ordinary_workspace_after_click",
                                expected_pid=installed_window.pid, region_window=region_window)
        require((selected.pid, selected.handle) == (ordinary.pid, ordinary.handle), "project_click_replaced_window")
        self.evidence["ordinary_project_click"] = self.evidence.pop("ordinary_workspace_after_click")
        if region_window is not None:
            self.capabilities["appRegionComparison"]["clickConfirmed"] = True
        self.close(selected)
        if portable is not None and self.windows_route == "direct":
            pid = diagnosed("windows_portable_direct_launch", self.desktop.launch_direct, portable)
            self.close(self.observe(portable, PROJECT_MARKER, "portable_authenticated_launch",
                                    expected_pid=pid, token_key="windowsPortableToken"))
        if self.suite == "ordinary":
            return
        cold, warm = fixture["routes"]
        self.desktop.launch(cold["uri"])
        first = self.observe(self.desktop.exe, cold["marker"], "cold_uri")
        self.focus_other(first)
        self.desktop.launch(warm["uri"])
        after = self.observe(self.desktop.exe, warm["marker"], "warm_uri_content")
        require((after.pid, after.handle) == (first.pid, first.handle), "warm_uri_replaced_window")
        self.evidence["warm_uri"] = self.evidence.pop("warm_uri_content")
        if isinstance(self.desktop, Windows):
            self.focus_other(after)
            self.desktop.launch()
            reopened = self.observe(self.desktop.exe, warm["marker"], "ordinary_reopen_content")
            require((reopened.pid, reopened.handle) == (after.pid, after.handle),
                    "reopen_replaced_window")
            self.evidence["ordinary_reopen"] = self.evidence.pop("ordinary_reopen_content")
            after = reopened
        self.close(after)


def foreground_other(desktop, window):
    current = desktop.foreground()
    return current is not None and current.pid != window.pid


def label_position(lines, label, *, exact=False):
    expected = normalize(label)
    for line in lines:
        tokens = line["words"]
        for start in range(len(tokens)):
            for end in range(start + 1, len(tokens) + 1):
                words = tokens[start:end]
                found = normalize(" ".join(word["text"] for word in words))
                if found == expected or (not exact and expected in found):
                    left = min(word["x"] for word in words)
                    top = min(word["y"] for word in words)
                    right = max(word["x"] + word["w"] for word in words)
                    bottom = max(word["y"] + word["h"] for word in words)
                    if right > left and bottom > top:
                        return (left + right) / 2, (top + bottom) / 2
                if len(found) >= len(expected):
                    break
    return None


def finalize_fixture(gate, desktop, daemon, installed, receipt):
    def remove_package():
        # Cleanup still runs when window closing fails. The Windows
        # uninstaller retains a locked executable rather than forcing it.
        if not installed or desktop.gone():
            return False
        desktop.uninstall()
        wait_for(desktop.gone, "package_removal", 40)
        return True

    failure = None
    for key, stage, operation in (
        ("desktopClosed", "desktop_cleanup", gate.cleanup),
        ("removed", "package_uninstall", remove_package),
        ("daemonCleaned", "daemon_cleanup", daemon.close),
    ):
        try:
            receipt[key] = diagnosed(stage, operation) is not False
        except Failure as error:
            receipt[key] = False
            receipt[key + "Failure"] = str(error)
            if failure is None:
                failure = error
    if failure is not None:
        raise failure


def macos_project_missing_in_both(comparison):
    return (comparison.get("sameForeground") is True
            and all(comparison.get(key, {}).get("projectVisible") is False for key in ("window", "screen")))


def macos_frame_probe_needed(receipt):
    return (receipt.get("failure") == "ordinary_authenticated_launch"
            and all(receipt.get(key) is True for key in ("desktopClosed", "removed", "daemonCleaned"))
            and macos_project_missing_in_both(receipt.get("capabilities", {}).get("appRegionComparison", {})))


def exercise_macos_frames(desktop, inputs, artifacts, observations, renderer_errors, cleanup, metal_stages=None):
    # The ordinary receipt is already complete. Start a new fixture so its
    # app requests, credentials and teardown belong to this diagnostic only.
    require(desktop.gone() and desktop.running_application() is None, "macos_frame_profile_not_fresh")
    with tempfile.TemporaryDirectory(prefix="vessel-macos-frame-") as work:
        scratch = Path(work)
        daemon = Daemon(inputs / "vessel-fork", scratch)
        gate = Gate(desktop, scratch, "ordinary", "direct")
        log = scratch / "frame-stderr.log"
        launch_attempted = False
        try:
            desktop.install(artifacts, scratch)
            wait_for(desktop.installed, "macos_frame_package_registration")
            daemon.start()
            daemon.seed(scratch)
            launch_attempted = True
            desktop.launch_frame_diagnostic(log, shadow=metal_stages is not None)
            app = wait_for(desktop.running_application, "macos_frame_process_unverified", 10)
            gate.windows.append(app)
            stages_complete_at = None

            def collect():
                nonlocal stages_complete_at
                collect_log(log, observations, renderer_errors, metal_stages)
                if metal_stages is not None:
                    return all("presented" in frames for frames in metal_stages.values())
                if len(observations) != len(FRAME_STAGES):
                    return False
                # GPUI's frame callback can precede renderer submission.
                now = time.monotonic()
                if stages_complete_at is None:
                    stages_complete_at = now
                return now - stages_complete_at >= 1.2

            wait_for(collect, "macos_frame_stages_incomplete", 15)
        finally:
            try:
                if launch_attempted and not gate.windows:
                    app = desktop.running_application()
                    if app is not None:
                        gate.windows.append(app)
            finally:
                try:
                    finalize_fixture(gate, desktop, daemon, True, cleanup)
                finally:
                    if launch_attempted and log.is_file():
                        collect_log(log, observations, renderer_errors, metal_stages)


def write_macos_frame_report(desktop, inputs, artifacts, ordinary_output):
    output = ordinary_output.with_name(FRAME_RECEIPT)
    if output.exists() or output.is_symlink():
        return
    observations = set()
    renderer_errors = {"bridgeReady": False, "categories": {}}
    cleanup = {}
    diagnostic = {"ordinaryReceiptSha256": hashlib.sha256(ordinary_output.read_bytes()).hexdigest()}
    try:
        diagnosed("macos_frame_diagnostic", exercise_macos_frames,
                  desktop, inputs, artifacts, observations, renderer_errors, cleanup)
    except Failure as error:
        diagnostic["failure"] = str(error)
    diagnostic["stages"] = {key: key in observations for key in FRAME_STAGES}
    diagnostic["rendererErrors"] = renderer_errors
    diagnostic["cleanup"] = cleanup
    with output.open("x", encoding="ascii") as receipt:
        receipt.write(json.dumps(diagnostic, indent=2) + "\n")


def dispatch(args):
    require(SHA.fullmatch(args.commit), "invalid_dispatch_commit")
    windows = sys.platform == "win32"
    require(windows or sys.platform == "darwin", "unsupported_desktop")
    for key in ("VESSEL_APP_HOME", "VESSEL_APP_HOST", "VESSEL_GPUI_PORT", "VESSEL_GPUI_ENDPOINT",
                "VESSEL_GPUI_SERVER_ID", "VESSEL_GPUI_PASSWORD_FILE"):
        require(key not in os.environ, "desktop_environment_not_clean")
    if not windows:
        require(all(key not in os.environ for key in (FRAME_DIAGNOSTICS_ENV, RENDER_ERRORS_ENV, METAL_DIAGNOSTICS_ENV)),
                "macos_ordinary_frame_diagnostics_enabled")
    require(not args.elevated_diagnostics or (windows and args.windows_launch == "shortcut"),
            "elevated_diagnostics_requires_shortcut")
    inputs = args.inputs.resolve()
    output = args.report.resolve()
    require(not output.exists(), "receipt_path_exists")
    require(re.fullmatch(r"[a-f0-9]{64}", args.manifest_sha256), "invalid_manifest_hash")
    artifacts, digests = select_artifacts(inputs / "packages", args.commit, args.manifest_sha256, windows)
    receipt = {
        "artifactCommit": args.commit, "daemonCommit": PIN,
        "manifestSha256": args.manifest_sha256, "sha256": digests,
        "platform": sys.platform, "osRelease": platform.release(),
        "architecture": platform.machine(), "suite": args.suite,
    }
    if windows:
        receipt["windowsRoute"] = args.windows_launch
    try:
        desktop = Windows(args.elevated_diagnostics) if windows else Mac()
        if windows:
            receipt["capabilities"] = {"windowsFixtureToken": desktop.fixture_token}
            require(desktop.fixture_token["adminMember"] == args.elevated_diagnostics,
                    "windows_fixture_group_requirement")
        require(desktop.gone(), "gpui_installation_not_fresh")
    except Failure as error:
        receipt["failure"] = str(error)
        output.write_text(json.dumps(receipt, indent=2) + "\n", encoding="ascii")
        raise
    with tempfile.TemporaryDirectory(prefix="vessel-native-desktop-") as work:
        scratch = Path(work)
        try:
            daemon = Daemon(inputs / "vessel-fork", scratch)
        except Failure as error:
            receipt["failure"] = str(error)
            output.write_text(json.dumps(receipt, indent=2) + "\n", encoding="ascii")
            raise
        gate = Gate(desktop, scratch, args.suite, args.windows_launch, args.macos_region_comparison)
        installed = False
        passed = False
        launch_ms = None
        try:
            installed = True
            portable = diagnosed("package_install", desktop.install, artifacts, scratch)
            wait_for(desktop.installed, "package_registration")
            gate.evidence["package_installed"] = {}
            if windows:
                diagnosed("windows_installed_artifact_identity", desktop.verify_installed_executable, portable)
                gate.evidence["windows_shortcut_target_verified"] = {}
            else:
                gate.capabilities = diagnosed("macos_permission_probe", desktop.permissions)
            diagnosed("pinned_daemon_start", daemon.start)
            try:
                fixture = diagnosed("authenticated_fixture_seed", daemon.seed, scratch)
            except Failure:
                try:
                    gate.launch_installed()
                except Failure as launch_error:
                    receipt["launchFailure"] = str(launch_error)
                raise
            receipt["unauthenticatedClientRejected"] = True
            receipt["fixtureProjectListed"] = True
            receipt["fixtureServerId"] = fixture["serverId"]
            launch_ms = time.time_ns() // 1_000_000
            installed_window = gate.launch_installed()
            gate.scenarios(portable, fixture, installed_window)
            passed = True
        except Failure as error:
            receipt["failure"] = str(error)
            raise
        finally:
            cleanup_ms = time.time_ns() // 1_000_000
            try:
                finalize_fixture(gate, desktop, daemon, installed, receipt)
            finally:
                if not windows:
                    cleanup_ok = all(receipt.get(key) is True for key in ("desktopClosed", "removed", "daemonCleaned"))
                    gate.macos_diagnostics(cleanup_ok)
                receipt["stages"] = gate.evidence
                receipt["capabilities"] = gate.capabilities
                receipt["ordinaryVisual"] = gate.ordinary_visual
                receipt["listenerState"] = daemon.listener_state
                receipt["listenerBind"] = daemon.listener_bind
                if launch_ms is not None:
                    receipt["daemonObservation"] = daemon_observations(
                        daemon.log, fixture["sdkClientIds"], launch_ms, cleanup_ms)
                receipt["lifecyclePassed"] = (passed and receipt.get("removed") is True
                                              and receipt.get("daemonCleaned") is True
                                              and receipt.get("desktopClosed") is True)
                if windows:
                    gate.capabilities["windowsFixtureToken"] = desktop.fixture_token
                    receipt["standardUserVerified"] = (
                        args.windows_launch == "direct" and receipt["lifecyclePassed"]
                        and all(gate.capabilities.get(key) == {"elevated": False, "adminMember": False}
                                for key in ("windowsFixtureToken", "windowsAppToken", "windowsPortableToken"))
                    )
                    if args.windows_launch == "direct" and receipt["lifecyclePassed"] and not receipt["standardUserVerified"]:
                        receipt["failure"] = "windows_direct_standard_user_unverified"
                receipt["passed"] = (receipt["lifecyclePassed"]
                                     and (not windows or receipt["standardUserVerified"]))
                output.write_text(json.dumps(receipt, indent=2) + "\n", encoding="ascii")
                if not windows and macos_frame_probe_needed(receipt):
                    try:
                        write_macos_frame_report(desktop, inputs, artifacts, output)
                    except OSError:
                        # The independently recorded ordinary failure owns the exit.
                        pass
    result = "lifecyclePassed" if windows and args.windows_launch == "shortcut" else "passed"
    require(receipt[result], "package_evidence_incomplete")
    print("Native desktop package fixture passed.")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--inputs", type=Path, required=True)
    parser.add_argument("--report", type=Path, required=True)
    parser.add_argument("--commit", required=True)
    parser.add_argument("--manifest-sha256", required=True)
    parser.add_argument("--suite", choices=["ordinary", "full"], default="full")
    parser.add_argument("--windows-launch", choices=["direct", "shortcut"], default="direct")
    parser.add_argument("--elevated-diagnostics", action="store_true")
    parser.add_argument("--macos-region-comparison", action="store_true")
    args = parser.parse_args()
    try:
        dispatch(args)
    except Failure as error:
        print(f"Native desktop package fixture failed: {error}", file=sys.stderr)
        return 1
    except (OSError, ValueError, KeyError, subprocess.SubprocessError) as error:
        # Raw paths, subprocess arguments and daemon output are local.
        print(f"Native desktop package fixture failed: {type(error).__name__}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
