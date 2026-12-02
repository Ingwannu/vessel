"""Own daemon process trees and a synthetic fixture, inside the seat's scratch."""

import json
import os
from pathlib import Path
import re
import secrets
import signal
import stat
import subprocess

from desktop import GateError, until

HERE = Path(__file__).resolve().parent


def stop(process):
    if process is None:
        return
    try:
        os.killpg(process.pid, signal.SIGTERM)
    except ProcessLookupError:
        pass
    try:
        process.wait(timeout=8)
    except subprocess.TimeoutExpired:
        os.killpg(process.pid, signal.SIGKILL)
        process.wait(timeout=5)


def launch(argv, directory, env, log):
    with log.open("ab") as streams:
        return subprocess.Popen(
            argv, cwd=directory, env=env, stdin=subprocess.DEVNULL,
            stdout=streams, stderr=streams, start_new_session=True,
        )


def child_env(root):
    root.mkdir(mode=0o700, parents=True, exist_ok=True)
    # Copy tool paths from the admitted account but no API keys, sockets, daemon
    # overrides, global git config, user profile or prior XDG state.
    env = {key: os.environ[key] for key in (
        "PATH", "DISPLAY", "XAUTHORITY", "LD_LIBRARY_PATH", "TESSDATA_PREFIX",
    ) if key in os.environ}
    for key, relative in {
        "HOME": ".", "USERPROFILE": ".", "XDG_CONFIG_HOME": "config",
        "XDG_DATA_HOME": "data", "XDG_CACHE_HOME": "cache", "XDG_STATE_HOME": "state",
        "XDG_RUNTIME_DIR": "runtime", "TMPDIR": "tmp", "VESSEL_CONFIG_DIR": "vessel-config",
    }.items():
        path = root / relative
        path.mkdir(mode=0o700, exist_ok=True)
        env[key] = str(path)
    env.update({
        "LANG": "C.UTF-8", "CI": "true", "GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": "/dev/null",
        "GIT_TERMINAL_PROMPT": "0", "SHELL": "/bin/bash", "TERM": "xterm-256color",
        "NO_PROXY": "localhost,127.0.0.1", "no_proxy": "localhost,127.0.0.1",
    })
    return env


def git(repo, *args):
    return subprocess.check_output(
        ["git", "-C", str(repo), *args], text=True, stderr=subprocess.DEVNULL,
        env={**os.environ, "GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": "/dev/null"},
        timeout=10,
    ).strip()


def prepare_repo(root, name, file_text):
    repo = root / name
    repo.mkdir()
    git(repo, "init", "--quiet", "-b", "main")
    git(repo, "config", "user.name", "Vessel Gate")
    git(repo, "config", "user.email", "gate@example.invalid")
    git(repo, "config", "core.hooksPath", "/dev/null")
    (repo / "fixture.txt").write_text(file_text + "\n", encoding="utf-8")
    git(repo, "add", "fixture.txt")
    git(repo, "commit", "--quiet", "-m", "Seed isolated Vessel workspace")
    git(repo, "branch", "gate-side")
    return repo


def prepare_plugin(root):
    plugin = root / "fixture-plugin"
    plugin.mkdir()
    (plugin / "paseo-plugin.json").write_text(json.dumps({
        "id": "vessel-gate-fixture",
        "name": "Gate Fixture Plugin",
        "requirements": {"paseo": ">=0.18.0"},
    }), encoding="utf-8")
    source = (HERE / "fixture-plugin.mjs").read_text(encoding="utf-8")
    marker = json.dumps(str(plugin / "usage-refresh"))
    (plugin / "index.server.ts").write_text(
        source.replace("__GATE_USAGE_REFRESH_MARKER__", marker), encoding="utf-8",
    )
    return plugin


class Daemon:
    def __init__(self, fork, root, private, name, *, require_auth=False):
        self.fork = fork
        self.root = root
        self.home = root / "daemon"
        self.home.mkdir(mode=0o700, parents=True)
        self.env = child_env(root / "home")
        self.env.update({
            "VESSEL_APP_HOME": str(self.home),
            "PASEO_NODE_ENV": "development",
            # A stable daemon-owned test ID lets OCR match exact host identity
            # without random runs of visually similar characters.
            "PASEO_SERVER_ID": f"srv_gate_{name}",
            "PASEO_RELAY_ENABLED": "false",
            "PASEO_SERVICE_PROXY_ENABLED": "false",
            "PASEO_DICTATION_ENABLED": "0",
            "PASEO_VOICE_MODE_ENABLED": "0",
            "PASEO_LOCAL_SPEECH_AUTO_DOWNLOAD": "0",
            "PASEO_WEB_UI_ENABLED": "false",
        })
        self.password = secrets.token_urlsafe(32) if require_auth else None
        self.log = private / f"{name}.log"
        self.sdk_log = private / f"{name}-sdk.log"
        self.process = None
        self.port = 0

    @property
    def endpoint(self):
        return f"127.0.0.1:{self.port}"

    def start(self):
        env = {**self.env, "PASEO_LISTEN": self.endpoint}
        if self.password:
            env["PASEO_PASSWORD"] = self.password
        self.process = launch(
            ["node", str(self.fork / "packages/cli/dist/index.js"), "daemon", "run",
             "--home", str(self.home)],
            self.fork, env, self.log,
        )
        self.port = until(self.ready_port, "daemon_loopback_listen", 35)

    def ready_port(self):
        if self.process.poll() is not None:
            raise GateError("daemon_process_exited")
        try:
            listen = json.loads((self.home / "paseo.pid").read_text())["listen"]
            match = re.fullmatch(r"127\.0\.0\.1:(\d+)", listen)
            if not match:
                raise GateError("daemon_non_loopback_endpoint")
            port = int(match[1])
            if port == 0 or port == 7767 or (self.port and port != self.port):
                raise GateError("daemon_unexpected_port")
            for name in ("paseo.pid", "server-id", "local-credential"):
                info = (self.home / name).lstat()
                if not stat.S_ISREG(info.st_mode) or info.st_uid != os.getuid() or info.st_mode & 0o077:
                    raise GateError("daemon_private_file_permissions")
            return port
        except (FileNotFoundError, json.JSONDecodeError, KeyError, TypeError):
            return None

    def sdk(self, operation, *args):
        argv = [
            "node", str(HERE / "fixture-sdk.mjs"), str(self.fork), str(self.home), self.endpoint,
            str(self.root / "manifest.json"), operation, *(str(arg) for arg in args),
        ]
        with self.sdk_log.open("ab") as log:
            try:
                result = subprocess.run(
                    argv, cwd=self.fork, env=self.env, text=True,
                    stdout=subprocess.PIPE, stderr=log, timeout=70, check=True,
                )
            except (subprocess.TimeoutExpired, subprocess.CalledProcessError) as error:
                raise GateError(f"sdk_{operation}") from error
        return result.stdout

    def close(self):
        stop(self.process)
        self.process = None
