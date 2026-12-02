"""Real shell dispatch, foreground-window witness and per-user installation."""

from dataclasses import dataclass
import hashlib
import json
import math
import os
from pathlib import Path
import platform
import plistlib
import shutil
import struct
import subprocess
import sys
import zipfile

from macos_frame_log import FRAME_DIAGNOSTICS_ENV, METAL_DIAGNOSTICS_ENV, RENDER_ERRORS_ENV

HERE = Path(__file__).resolve().parent
WINDOWS_OCR_FAILURES = frozenset({"windows_ocr_helper_timeout", "windows_ocr_helper_failed",
                                 "windows_ocr_output_utf8", "windows_ocr_output_json"})


class Failure(Exception):
    """A safe stage name that can be emitted into CI logs."""


def require(condition, stage):
    if not condition:
        raise Failure(stage)


def run(args, *, timeout=30, capture=False, **kwargs):
    if sys.platform == "win32":
        kwargs.setdefault("creationflags", subprocess.CREATE_NO_WINDOW)
    return subprocess.run(
        args, check=True, timeout=timeout, stdin=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL, stdout=subprocess.PIPE if capture else subprocess.DEVNULL,
        **kwargs,
    ).stdout


@dataclass(frozen=True)
class Window:
    pid: int
    handle: int
    executable: Path
    rect: tuple = ()


class Windows:
    def __init__(self, allow_elevated_diagnostics):
        self.allow_elevated_diagnostics = allow_elevated_diagnostics
        import ctypes
        from ctypes import wintypes

        require(not hasattr(ctypes.WinDLL("ntdll"), "wine_get_version"), "windows_no_wine")
        require(platform.machine().lower() in {"amd64", "x86_64"}, "windows_x64_required")
        self.ctypes = ctypes
        self.types = wintypes
        self.user = ctypes.WinDLL("user32", use_last_error=True)
        self.kernel = ctypes.WinDLL("kernel32", use_last_error=True)
        self.user.GetForegroundWindow.restype = wintypes.HWND
        self.user.GetWindowThreadProcessId.argtypes = [
            wintypes.HWND, ctypes.POINTER(wintypes.DWORD),
        ]
        self.user.GetWindowRect.argtypes = [wintypes.HWND, ctypes.POINTER(wintypes.RECT)]
        self.user.PostMessageW.argtypes = [
            wintypes.HWND, wintypes.UINT, wintypes.WPARAM, wintypes.LPARAM,
        ]
        self.kernel.OpenProcess.argtypes = [wintypes.DWORD, wintypes.BOOL, wintypes.DWORD]
        self.kernel.OpenProcess.restype = wintypes.HANDLE
        self.kernel.QueryFullProcessImageNameW.argtypes = [
            wintypes.HANDLE, wintypes.DWORD, wintypes.LPWSTR, ctypes.POINTER(wintypes.DWORD),
        ]
        self.kernel.CloseHandle.argtypes = [wintypes.HANDLE]
        self.kernel.GetCurrentProcess.restype = wintypes.HANDLE
        self.kernel.ProcessIdToSessionId.argtypes = [wintypes.DWORD, ctypes.POINTER(wintypes.DWORD)]
        session = wintypes.DWORD()
        require(self.kernel.ProcessIdToSessionId(os.getpid(), ctypes.byref(session))
                and session.value != 0, "windows_interactive_user_session")
        self.fixture_token = self.process_token(self.kernel.GetCurrentProcess())
        require(self.user.GetForegroundWindow(), "windows_unlocked_desktop")
        self.user.SetProcessDPIAware()

        self.install_dir = Path(os.environ["LOCALAPPDATA"]) / "Programs/Vessel GPUI"
        self.exe = self.install_dir / "vessel-gpui.exe"
        self.shortcut = Path(os.environ["APPDATA"]) / (
            "Microsoft/Windows/Start Menu/Programs/Vessel GPUI.lnk"
        )
        self.protocol = r"Software\Classes\vessel-gpui"
        self.uninstall_key = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\VesselGPUI"
        self.powershell = Path(os.environ["SystemRoot"]) / (
            "System32/WindowsPowerShell/v1.0/powershell.exe"
        )
        self.distractor = None
        self.binaries = set()
        self.children = {}

    def window_token(self, window):
        process = self.open_expected_process(window, "windows_app_token_process")
        try:
            return self.process_token(process)
        finally:
            self.kernel.CloseHandle(process)

    def process_token(self, process):
        tc, types = self.ctypes, self.types
        advapi = tc.WinDLL("advapi32", use_last_error=True)
        advapi.OpenProcessToken.argtypes = [types.HANDLE, types.DWORD, tc.POINTER(types.HANDLE)]
        advapi.GetTokenInformation.argtypes = [
            types.HANDLE, tc.c_int, tc.c_void_p, types.DWORD, tc.POINTER(types.DWORD),
        ]
        advapi.DuplicateToken.argtypes = [types.HANDLE, tc.c_int, tc.POINTER(types.HANDLE)]
        advapi.CreateWellKnownSid.argtypes = [tc.c_int, tc.c_void_p, tc.c_void_p, tc.POINTER(types.DWORD)]
        advapi.CheckTokenMembership.argtypes = [types.HANDLE, tc.c_void_p, tc.POINTER(types.BOOL)]
        token = types.HANDLE()
        membership_token = types.HANDLE()
        try:
            # TOKEN_QUERY | TOKEN_DUPLICATE. CheckTokenMembership needs an impersonation token.
            require(advapi.OpenProcessToken(process, 0xA, tc.byref(token)), "windows_process_token_query")
            elevation, size = types.DWORD(), types.DWORD()
            require(advapi.GetTokenInformation(token, 20, tc.byref(elevation),
                                               tc.sizeof(elevation), tc.byref(size)),
                    "windows_token_elevation_read")
            require(advapi.DuplicateToken(token, 2, tc.byref(membership_token)), "windows_token_duplicate")
            sid_size = types.DWORD(68)
            sid = tc.create_string_buffer(sid_size.value)
            # WinBuiltinAdministratorsSid identifies the group on localized systems.
            require(advapi.CreateWellKnownSid(26, None, sid, tc.byref(sid_size)), "windows_admin_sid")
            member = types.BOOL()
            require(advapi.CheckTokenMembership(membership_token, sid, tc.byref(member)),
                    "windows_token_membership_read")
            return {"elevated": bool(elevation.value), "adminMember": bool(member.value)}
        finally:
            if membership_token:
                self.kernel.CloseHandle(membership_token)
            if token:
                self.kernel.CloseHandle(token)

    def foreground(self):
        tc, types = self.ctypes, self.types
        hwnd = self.user.GetForegroundWindow()
        if not hwnd:
            return None
        pid = types.DWORD()
        self.user.GetWindowThreadProcessId(hwnd, tc.byref(pid))
        process = self.kernel.OpenProcess(4096, False, pid.value)  # Query limited information.
        if not process:
            return None
        try:
            executable = self.process_image(process)
            if executable is None:
                return None
        finally:
            self.kernel.CloseHandle(process)
        rect = types.RECT()
        if not self.user.GetWindowRect(hwnd, tc.byref(rect)):
            return None
        return Window(pid.value, hwnd, executable,
                      (rect.left, rect.top, rect.right - rect.left, rect.bottom - rect.top))

    def process_image(self, process):
        length = self.types.DWORD(32768)
        name = self.ctypes.create_unicode_buffer(length.value)
        if self.kernel.QueryFullProcessImageNameW(process, 0, name, self.ctypes.byref(length)):
            return Path(name.value)
        return None

    def open_expected_process(self, window, stage):
        process = self.kernel.OpenProcess(4096, False, window.pid)
        require(process, stage)
        try:
            image = self.process_image(process)
            require(image is not None and image.resolve() == window.executable.resolve(), stage)
        except (Failure, OSError):
            self.kernel.CloseHandle(process)
            raise
        return process

    def screenshot(self, window, output):
        left, top, width, height = window.rect
        require(width > 150 and height > 150, "windows_window_bounds")
        run([self.powershell, "-NoProfile", "-NonInteractive", "-File",
             HERE / "windows-capture.ps1", "-Left", str(left), "-Top", str(top),
             "-Width", str(width), "-Height", str(height), "-OutFile", output],
            creationflags=subprocess.CREATE_NO_WINDOW)

    def ocr(self, frame):
        try:
            output = run([self.powershell, "-NoProfile", "-NonInteractive", "-File",
                          HERE / "windows-ocr.ps1", "-Image", frame], timeout=12, capture=True,
                         creationflags=subprocess.CREATE_NO_WINDOW)
        except subprocess.TimeoutExpired:
            raise Failure("windows_ocr_helper_timeout") from None
        except subprocess.CalledProcessError:
            raise Failure("windows_ocr_helper_failed") from None
        try:
            decoded = output.decode("utf-8")
        except UnicodeError:
            raise Failure("windows_ocr_output_utf8") from None
        try:
            lines = json.loads(decoded)
        except ValueError:
            raise Failure("windows_ocr_output_json") from None
        require(isinstance(lines, list), "windows_ocr_output_json")
        return lines

    def click(self, window, point, frame_bounds):
        del frame_bounds
        x, y = point
        left, top, _, _ = window.rect
        require(self.user.SetCursorPos(left + int(x), top + int(y)), "windows_pointer_move")
        self.user.mouse_event(2, 0, 0, 0, 0)
        self.user.mouse_event(4, 0, 0, 0, 0)

    @staticmethod
    def registry(key, name=""):
        import winreg

        try:
            with winreg.OpenKey(winreg.HKEY_CURRENT_USER, key) as handle:
                return winreg.QueryValueEx(handle, name)[0]
        except FileNotFoundError:
            return None

    @staticmethod
    def has_registry_key(key):
        import winreg

        try:
            with winreg.OpenKey(winreg.HKEY_CURRENT_USER, key):
                return True
        except FileNotFoundError:
            return False

    def install(self, artifacts, scratch):
        run([artifacts["setup"], "/S"], timeout=90)
        # The portable program must come from the independently hashed ZIP.
        with zipfile.ZipFile(artifacts["zip"]) as archive:
            portable = scratch / "portable"
            portable.mkdir()
            binary = portable / "vessel-gpui.exe"
            with archive.open("Vessel GPUI/vessel-gpui.exe") as entry, binary.open("xb") as target:
                shutil.copyfileobj(entry, target)
        return binary

    def gone(self):
        return (not self.install_dir.exists() and not self.install_dir.is_symlink()
                and not self.shortcut.exists() and not self.shortcut.is_symlink()
                and not self.has_registry_key(self.protocol)
                and not self.has_registry_key(self.uninstall_key))

    def installed(self):
        return (self.exe.is_file() and self.shortcut.is_file()
                and self.registry(self.uninstall_key, "DisplayName") == "Vessel GPUI"
                and self.registry(self.protocol, "URL Protocol") == ""
                and self.registry(self.protocol + r"\shell\open\command")
                == f'"{self.exe}" "%1"')

    def verify_installed_executable(self, portable):
        # The checked installer and ZIP are created from one MSVC binary.
        require(not self.exe.is_symlink() and not self.shortcut.is_symlink(),
                "windows_installed_file_alias")
        with self.exe.open("rb") as installed, portable.open("rb") as reference:
            require(hashlib.file_digest(installed, "sha256").digest()
                    == hashlib.file_digest(reference, "sha256").digest(), "windows_installed_binary_digest")
        script = ("[Console]::OutputEncoding=[Text.UTF8Encoding]::new($false); "
                  "$link=(New-Object -ComObject WScript.Shell).CreateShortcut($env:VESSEL_FIXTURE_SHORTCUT); "
                  "@{target=$link.TargetPath; arguments=$link.Arguments} | ConvertTo-Json -Compress")
        shortcut = json.loads(run([self.powershell, "-NoProfile", "-NonInteractive", "-Command", script],
                                  capture=True, env={**os.environ, "VESSEL_FIXTURE_SHORTCUT": str(self.shortcut)}))
        require(shortcut["arguments"] == "" and Path(shortcut["target"]).resolve() == self.exe.resolve(),
                "windows_shortcut_target")
        self.binaries.update((self.exe.resolve(), portable.resolve()))

    def launch(self, target=None):
        os.startfile(str(self.shortcut if target is None else target))

    def launch_direct(self, executable):
        require(executable.resolve() in self.binaries, "windows_direct_executable_unverified")
        child = subprocess.Popen([str(executable)], shell=False, stdin=subprocess.DEVNULL,
                                 stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        self.children[child.pid] = child
        return child.pid

    def distract(self, _scratch):
        script = ("Add-Type -AssemblyName System.Windows.Forms; "
                  "$f=New-Object Windows.Forms.Form; $f.Text='Vessel Fixture Focus'; "
                  "$f.TopMost=$false; [void]$f.ShowDialog()")
        self.close_distractor()
        self.distractor = subprocess.Popen(
            [self.powershell, "-NoProfile", "-Command", script],
            creationflags=subprocess.CREATE_NO_WINDOW,
            stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
        )

    def post_close(self, window):
        owner = self.types.DWORD()
        self.user.GetWindowThreadProcessId(window.handle, self.ctypes.byref(owner))
        require(owner.value == window.pid, "windows_window_owner_changed")
        process = self.open_expected_process(window, "windows_close_process_identity")
        try:
            require(self.user.PostMessageW(window.handle, 16, 0, 0), "windows_close_request")
        finally:
            self.kernel.CloseHandle(process)

    @staticmethod
    def alive(pid):
        # Called only for the app PID captured in the fixture's own session.
        try:
            query_windows_pid(pid)
            return True
        except ProcessLookupError:
            return False

    def uninstall(self):
        uninstaller = self.install_dir / "uninstall.exe"
        require(uninstaller.is_file(), "windows_uninstaller_missing")
        run([uninstaller, "/S"], timeout=90)

    def close_distractor(self):
        if self.distractor and self.distractor.poll() is None:
            self.distractor.terminate()
            self.distractor.wait(timeout=6)

    def cleanup(self):
        try:
            # A Popen handle refers only to the process created by this attempt,
            # even when that process never supplied a foreground HWND.
            for child in self.children.values():
                if child.poll() is None:
                    child.terminate()
                    child.wait(timeout=6)
        finally:
            self.close_distractor()


def query_windows_pid(pid):
    import ctypes
    from ctypes import wintypes

    kernel = ctypes.WinDLL("kernel32", use_last_error=True)
    kernel.OpenProcess.argtypes = [wintypes.DWORD, wintypes.BOOL, wintypes.DWORD]
    kernel.OpenProcess.restype = wintypes.HANDLE
    kernel.CloseHandle.argtypes = [wintypes.HANDLE]
    handle = kernel.OpenProcess(4096, False, pid)
    if not handle:
        if ctypes.get_last_error() == 87:
            raise ProcessLookupError(pid)
        raise Failure("windows_process_access")
    status = wintypes.DWORD()
    kernel.GetExitCodeProcess.argtypes = [wintypes.HANDLE, ctypes.POINTER(wintypes.DWORD)]
    try:
        require(kernel.GetExitCodeProcess(handle, ctypes.byref(status)), "windows_process_status")
    finally:
        kernel.CloseHandle(handle)
    if status.value != 259:  # STILL_ACTIVE.
        raise ProcessLookupError(pid)


class Mac:
    def __init__(self):
        require(platform.machine() == "arm64", "macos_arm64_required")
        require(os.getuid() != 0, "macos_standard_user")
        require(Path("/dev/console").stat().st_uid == os.getuid(), "macos_active_gui_user")
        self.app = Path.home() / "Applications/Vessel GPUI.app"
        self.exe = self.app / "Contents/MacOS/vessel-gpui"
        self.bundle_id = "net.teamwicked.vessel.gpui"
        self.visual = Path(os.environ["VESSEL_MACOS_VISUAL"])

    def permissions(self):
        return json.loads(run([self.visual, "permissions"], capture=True))

    def hardware(self):
        return json.loads(run([self.visual, "hardware"], timeout=8, capture=True))

    def frame_sample(self, window, frame):
        sample = json.loads(run([self.visual, "frame", frame], timeout=8, capture=True))
        _, _, width, height = window.rect
        sample.update(pointWidth=round(width), pointHeight=round(height),
                      scaleXPercent=round(100 * sample["pixelWidth"] / width),
                      scaleYPercent=round(100 * sample["pixelHeight"] / height))
        return sample

    def launch_reference(self, scratch, metal_dir=None):
        # Launch Services gives the control the same activation path as a
        # native application opened from the logged-in user's desktop.
        contents = scratch / "Capture Reference.app/Contents"
        binary = contents / "MacOS/capture-reference"
        binary.parent.mkdir(parents=True)
        shutil.copy2(self.visual, binary)
        with (contents / "Info.plist").open("xb") as info:
            plistlib.dump({
                "CFBundleIdentifier": "org.vessel.fixture.capture-reference",
                "CFBundleExecutable": binary.name,
                "CFBundleName": "Capture Reference",
                "CFBundlePackageType": "APPL",
                "NSPrincipalClass": "NSApplication",
            }, info)
        run(["codesign", "--force", "--sign", "-", contents.parent], timeout=15)
        pid_file = scratch / "capture-reference.pid"
        command = ["open", "-n", contents.parent, "--args", "reference", pid_file]
        if metal_dir is not None:
            command.append(metal_dir)
        run(command, timeout=8)
        return binary, pid_file

    def foreground(self):
        return self.window_info(["foreground"])

    def window_for_pid(self, pid):
        return self.window_info(["window", str(pid)])

    def running_application(self):
        return self.window_info(["application", str(self.exe)])

    def window_info(self, command):
        data = json.loads(run([self.visual, *command], timeout=8, capture=True))
        if data is None:
            return None
        box = data["bounds"]
        rect = (box["X"], box["Y"], box["Width"], box["Height"]) if box else ()
        return Window(data["pid"], data["window"], Path(data["path"]), rect)

    def screenshot(self, window, output):
        # WindowServer reports content bounds in points, excluding the shadow.
        run(["screencapture", "-x", "-o", "-l", str(window.handle), output], timeout=8)

    def screenshot_region(self, window, output):
        left, top, width, height = window.rect
        box = (left, top, width, height)
        require(all(float(coordinate).is_integer() for coordinate in box) and width > 0 and height > 0,
                "macos_region_integral_bounds")
        # Restrict the diagnostic to the main display to avoid clipping or
        # translating between displays with different origins and scale.
        display = json.loads(run([self.visual, "main-display"], timeout=8, capture=True))
        require(display[:2] == [0, 0] and 0 <= left and 0 <= top
                and left + width <= display[2] and top + height <= display[3],
                "macos_region_outside_main_display")
        require(self.foreground() == window, "macos_region_window_changed")
        rectangle = ",".join(str(int(value)) for value in box)
        run(["screencapture", "-x", f"-R{rectangle}", output], timeout=8)
        require(self.foreground() == window, "macos_region_window_changed")
        with output.open("rb") as png:
            header = png.read(24)
        require(len(header) == 24 and header.startswith(b"\x89PNG\r\n\x1a\n"), "macos_region_png")
        pixel_width, pixel_height = struct.unpack(">II", header[16:24])
        require(abs(pixel_width - width * display[4] / display[2]) <= 2
                and abs(pixel_height - height * display[5] / display[3]) <= 2,
                "macos_region_display_scale")
        return int(display[6])

    def metal_sample(self, window, frame, points):
        left, top, width, height = window.rect
        with frame.open("rb") as png:
            header = png.read(24)
        require(len(header) == 24 and header.startswith(b"\x89PNG\r\n\x1a\n"), "macos_region_png")
        pixel_width, pixel_height = struct.unpack(">II", header[16:24])
        coordinates = []
        for x, y in points:
            require(left < x < left + width and top < y < top + height, "metal_reference_sample_points")
            coordinates.extend((str(int((x - left) * pixel_width / width)),
                                str(int((y - top) * pixel_height / height))))
        colors = json.loads(run([self.visual, "sample-colors", frame, *coordinates], timeout=4, capture=True))
        require(isinstance(colors, list) and len(colors) == 3
                and all(value in ("red", "blue", "other") for value in colors), "metal_reference_sample_result")
        return colors[0] if colors.count(colors[0]) == 3 else "other"

    def ocr(self, frame):
        return json.loads(run([self.visual, "ocr", frame], timeout=12, capture=True))

    def click(self, window, point, frame_bounds):
        x, y = point
        left, top, width, height = window.rect
        frame_width, frame_height = frame_bounds
        require(0 <= x < frame_width and 0 <= y < frame_height
                and math.isclose(frame_width / width, frame_height / height, rel_tol=0.02),
                "macos_frame_window_scale")
        run([self.visual, "click", str(left + x * width / frame_width),
             str(top + y * height / frame_height)])

    def install(self, artifacts, scratch):
        stage = scratch / "macos"
        run(["ditto", "-x", "-k", artifacts["zip"], stage], timeout=60)
        staged_app = stage / self.app.name
        run(["codesign", "--verify", "--strict", staged_app])
        self.app.parent.mkdir(exist_ok=True)
        require(not self.app.exists(), "macos_profile_preexisting_package")
        shutil.move(staged_app, self.app)

    def installed(self):
        if not self.exe.is_file():
            return False
        with (self.app / "Contents/Info.plist").open("rb") as stream:
            info = plistlib.load(stream)
        return (info["CFBundleIdentifier"] == self.bundle_id
                and any("vessel-gpui" in entry["CFBundleURLSchemes"]
                        for entry in info["CFBundleURLTypes"]))

    def gone(self):
        return not self.app.exists() and not self.app.is_symlink()

    def launch(self, target=None):
        run(["open", self.app if target is None else target], timeout=8)

    def launch_frame_diagnostic(self, log, shadow=False):
        log.touch(mode=0o600, exist_ok=False)
        command = ["open", "-n", "--env", f"{FRAME_DIAGNOSTICS_ENV}=1", "--env", f"{RENDER_ERRORS_ENV}=1"]
        filters = "off,vessel_gpui_macos_frame=info,vessel_gpui_macos_render_error=info"
        if shadow:
            command.extend(("--env", f"{METAL_DIAGNOSTICS_ENV}=1"))
            filters += ",vessel_gpui_macos_metal=info"
        command.extend(("--env", f"RUST_LOG={filters}", "--stderr", log, "--stdout", os.devnull, self.app))
        run(command, timeout=8)

    @staticmethod
    def distract(scratch):
        run(["open", scratch], timeout=8)  # Finder opens this fixture folder.

    @staticmethod
    def post_close(window):
        name = run(["ps", "-p", str(window.pid), "-o", "comm="], capture=True).decode().strip()
        require(Path(name).resolve() == window.executable.resolve(), "macos_window_owner_changed")
        os.kill(window.pid, 15)

    @staticmethod
    def alive(pid):
        try:
            os.kill(pid, 0)
            return True
        except ProcessLookupError:
            return False

    def uninstall(self):
        require(self.app.is_dir() and not self.app.is_symlink(), "macos_bundle_missing")
        shutil.rmtree(self.app)

    @staticmethod
    def cleanup():
        pass
