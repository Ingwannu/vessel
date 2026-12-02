"""Real shell dispatch, foreground-window witness and per-user installation."""

from dataclasses import dataclass
import json
import math
import os
from pathlib import Path
import platform
import plistlib
import shutil
import subprocess
import sys
import zipfile

HERE = Path(__file__).resolve().parent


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
        self.app_elevated = set()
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
        self.kernel.ProcessIdToSessionId.argtypes = [wintypes.DWORD, ctypes.POINTER(wintypes.DWORD)]
        session = wintypes.DWORD()
        require(self.kernel.ProcessIdToSessionId(os.getpid(), ctypes.byref(session))
                and session.value != 0, "windows_interactive_user_session")
        self.fixture_elevated = bool(ctypes.WinDLL("shell32").IsUserAnAdmin())
        require(not self.fixture_elevated or self.allow_elevated_diagnostics,
                "windows_standard_user")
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

    def check_app_token(self, process):
        tc, types = self.ctypes, self.types
        advapi = tc.WinDLL("advapi32", use_last_error=True)
        advapi.OpenProcessToken.argtypes = [types.HANDLE, types.DWORD, tc.POINTER(types.HANDLE)]
        advapi.GetTokenInformation.argtypes = [
            types.HANDLE, tc.c_int, tc.c_void_p, types.DWORD, tc.POINTER(types.DWORD),
        ]
        token = types.HANDLE()
        require(advapi.OpenProcessToken(process, 8, tc.byref(token)), "windows_app_token_query")
        try:
            elevation, size = types.DWORD(), types.DWORD()
            require(advapi.GetTokenInformation(token, 20, tc.byref(elevation),
                                               tc.sizeof(elevation), tc.byref(size)),
                    "windows_app_token_read")
            self.app_elevated.add(bool(elevation.value))
            require(not elevation.value or self.allow_elevated_diagnostics,
                    "windows_app_requires_unelevated_token")
        finally:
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
            length = types.DWORD(32768)
            name = tc.create_unicode_buffer(length.value)
            if not self.kernel.QueryFullProcessImageNameW(process, 0, name, tc.byref(length)):
                return None
            executable = Path(name.value)
            if executable.name.casefold() == "vessel-gpui.exe":
                self.check_app_token(process)
        finally:
            self.kernel.CloseHandle(process)
        rect = types.RECT()
        if not self.user.GetWindowRect(hwnd, tc.byref(rect)):
            return None
        return Window(pid.value, hwnd, executable,
                      (rect.left, rect.top, rect.right - rect.left, rect.bottom - rect.top))

    def screenshot(self, window, output):
        left, top, width, height = window.rect
        require(width > 150 and height > 150, "windows_window_bounds")
        run([self.powershell, "-NoProfile", "-NonInteractive", "-File",
             HERE / "windows-capture.ps1", "-Left", str(left), "-Top", str(top),
             "-Width", str(width), "-Height", str(height), "-OutFile", output],
            creationflags=subprocess.CREATE_NO_WINDOW)

    def ocr(self, frame):
        return json.loads(run([self.powershell, "-NoProfile", "-NonInteractive", "-File",
                               HERE / "windows-ocr.ps1", "-Image", frame],
                              timeout=12, capture=True))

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

    def launch(self, target=None):
        os.startfile(str(self.shortcut if target is None else target))

    def distract(self, _scratch):
        script = ("Add-Type -AssemblyName System.Windows.Forms; "
                  "$f=New-Object Windows.Forms.Form; $f.Text='Vessel Fixture Focus'; "
                  "$f.TopMost=$false; [void]$f.ShowDialog()")
        self.cleanup()
        self.distractor = subprocess.Popen(
            [self.powershell, "-NoProfile", "-Command", script],
            creationflags=subprocess.CREATE_NO_WINDOW,
            stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
        )

    def post_close(self, window):
        owner = self.types.DWORD()
        self.user.GetWindowThreadProcessId(window.handle, self.ctypes.byref(owner))
        require(owner.value == window.pid, "windows_window_owner_changed")
        require(self.user.PostMessageW(window.handle, 16, 0, 0), "windows_close_request")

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

    def cleanup(self):
        if self.distractor and self.distractor.poll() is None:
            self.distractor.terminate()
            self.distractor.wait(timeout=6)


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

    def foreground(self):
        data = json.loads(run([self.visual, "foreground"], timeout=8, capture=True))
        if data is None:
            return None
        box = data["bounds"]
        rect = (box["X"], box["Y"], box["Width"], box["Height"]) if box else ()
        return Window(data["pid"], data["window"], Path(data["path"]), rect)

    def screenshot(self, window, output):
        # WindowServer reports content bounds in points, excluding the shadow.
        run(["screencapture", "-x", "-o", "-l", str(window.handle), output], timeout=8)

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
