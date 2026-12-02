"""Write each GPUI flow verdict only after the mounted UI and relevant daemon outcome."""

import hashlib
import json
import os
from pathlib import Path
import shutil
import signal
import subprocess
import sys

from desktop import Desktop, GateError, until
from fixtures import Daemon, child_env, git, launch, prepare_plugin, prepare_repo, stop
from packaging_checks import check_electron, run_packaging

FLOWS = (
    "local hello, auth, identity and reconnect", "host list and select",
    "project list and select", "workspace list and open", "agent list and open",
    "historical and live timeline", "prompt submit, acknowledgement and visible turn",
    "terminal input and output", "file browse, read and save", "changes, status, diff and branch",
    "settings round trip", "provider and profile read/write", "schedules",
    "notifications", "usage", "plugins", "separate installed desktop launch and daemon connection",
)


class SetupBlocked(GateError):
    """A real upstream fixture action could not prepare this row."""


class Ledger:
    def __init__(self, out):
        self.out = out
        self.rows = {index: ("pending", "unwitnessed") for index in range(1, len(FLOWS) + 1)}
        self.packages = {
            "electron-source": ("pending", "unwitnessed"),
            "electron-linux-appimage": ("pending", "unwitnessed"),
            "gpui-linux-deb-extracted": ("pending", "unwitnessed"),
            "gpui-linux-cold-uri-argv": ("pending", "unwitnessed"),
            "gpui-linux-os-handler-warm": ("pending", "requires_os_registered_install"),
            "gpui-windows": ("pending", "requires_windows_desktop"),
            "gpui-macos": ("pending", "requires_macos_desktop"),
        }

    def save(self):
        with (self.out / "flows.tsv").open("w", encoding="utf-8") as file:
            file.write("flow\tname\tresult\tevidence\n")
            for index, name in enumerate(FLOWS, 1):
                status, evidence = self.rows[index]
                file.write(f"{index}\t{name}\t{status}\t{evidence}\n")
        with (self.out / "desktop-packaging.tsv").open("w", encoding="utf-8") as file:
            file.write("surface\tresult\tevidence\n")
            for name, (status, evidence) in self.packages.items():
                file.write(f"{name}\t{status}\t{evidence}\n")

    def attempt(self, index, action, desktop=None):
        if desktop is not None:
            desktop.receipts.clear()
        try:
            result = action()
            evidence = list(desktop.receipts) if desktop else []
            if result:
                evidence.append(result)
            self.rows[index] = ("witnessed", ";".join(evidence))
        except (GateError, OSError, ValueError, subprocess.SubprocessError) as error:
            detail = str(error) if isinstance(error, GateError) else type(error).__name__
            if desktop is not None:
                desktop.record_failure(index)
            partial = desktop.receipts if desktop is not None else []
            status = "pending" if isinstance(error, SetupBlocked) else "failed"
            self.rows[index] = (status, ";".join([detail, *partial]))
        self.save()

    def block(self, reason):
        for index, (status, _) in self.rows.items():
            if status == "pending":
                self.rows[index] = ("pending", reason)
        self.save()

    def count(self):
        return sum(status == "witnessed" for status, _ in self.rows.values())


class Scenario:
    def __init__(self, fork, scratch, ledger, private):
        self.fork = fork
        self.scratch = scratch
        self.private = private
        self.ledger = ledger
        self.daemon = Daemon(fork, scratch / "manager", private, "manager", require_auth=True)
        self.peer = Daemon(fork, scratch / "peer", private, "peer")
        self.app = None
        self.desktop = None
        self.manager_host = None
        self.peer_host = None
        self.initial_evidence = []
        self.history_evidence = []
        self.seeded = set()
        self.workspace_verified = False
        self.agent_open = False
        self.send_clicked = False
        self.repo = prepare_repo(scratch, "Gate-Project", "Gate File Original")
        self.peer_repo = prepare_repo(scratch, "Gate-Peer-Project", "Gate Peer File Contents")
        self.plugin = prepare_plugin(scratch)

    def app_env(self, name):
        env = child_env(self.scratch / name)
        env.update({
            "VESSEL_APP_HOME": str(self.daemon.home),
            "VESSEL_GPUI_PORT": str(self.daemon.port),
            "VESSEL_APP_NO_UPDATE": "1",
            "VESSEL_APP_LANG": "en",
            "VESSEL_APP_THEME": "light",
            "VESSEL_APP_SIZE": "1500x920",
            "GPUI_X11_SCALE_FACTOR": "1",
            "LIBGL_ALWAYS_SOFTWARE": "1",
        })
        # GPUI may choose Vulkan even when GL is configured for software.
        icds = sorted(Path("/usr/share/vulkan/icd.d").glob("lvp_icd*.json"))
        if icds:
            env["VK_ICD_FILENAMES"] = str(icds[0])
        return env

    def open_app(self, executable, name, *args):
        self.app = launch([str(executable), *args], self.scratch, self.app_env(name), self.private / f"{name}.log")
        return Desktop(self.app, self.private)

    def prepare(self):
        self.daemon.start()
        self.daemon.sdk("unauthorized")
        self.manager_host = json.loads(self.daemon.sdk("identity"))
        # If remote host support is unavailable, keep testing independent rows.
        try:
            self.peer.start()
            self.peer.sdk("peer", self.peer_repo)
            self.peer_host = json.loads(self.peer.sdk("identity"))
            peer_endpoint = self.peer.endpoint
        except GateError:
            peer_endpoint = ""
        self.daemon.sdk("seed", self.repo)
        fixtures = [
            ("seed-agent",), ("seed-settings",), ("seed-schedule",), ("seed-plugin", self.plugin),
        ]
        if peer_endpoint:
            fixtures.append(("seed-host", peer_endpoint))
        for operation in fixtures:
            try:
                self.daemon.sdk(*operation)
                self.seeded.add(operation[0])
            except GateError:
                # Keep independent rows running. The affected rows report this
                # fixture prerequisite before attempting any feature action.
                pass
        self.desktop = self.open_app(Path(os.environ["GATE_NATIVE_BIN"]).resolve(), "native")
        self.desktop.visible("Connected", "main_connected", region="header")
        self.desktop.visible(self.manager_host["serverId"], "main_server_identity", region="header")
        self.initial_evidence = self.desktop.receipts.copy()

    def hosts(self):
        if self.peer_host is None:
            raise GateError("peer_fixture_unavailable")
        ui = self.desktop
        ui.nav("Hosts")
        ui.click("Gate Remote Host", "host_choose_remote", region="content")
        try:
            ui.nav("Projects")
            ui.visible(self.peer_host["serverId"], "host_routed_identity", region="header")
            ui.visible("Gate Peer Project", "host_routed_project", region="content")
        finally:
            # The remaining fixture belongs to the manager even if peer proof fails.
            ui.nav("Hosts")
            ui.click("Local daemon", "host_choose_local", region="content")
            ui.nav("Projects")
            ui.visible(self.manager_host["serverId"], "host_manager_identity", region="header")
            ui.visible("Gate Project", "host_local_project", region="content")

    def project(self):
        ui = self.desktop
        ui.nav("Projects")
        ui.click("Gate Project", "project_choose", region="content", exact=True)
        ui.visible("Gate Workshop", "project_workspace_list", region="content")

    def select_workspace(self):
        ui = self.desktop
        ui.nav("Projects")
        # The project row may have acquired its selected label during row 03.
        # The workspace list is the evidence that selection already succeeded.
        if ui.locate("Gate Workshop", region="content") is None:
            ui.click("Gate Project", "workspace_select_project", region="content")
        # Icons and selected-row adornments can join a label's OCR line.
        ui.click("Gate Workshop", "workspace_choose", region="content")

    def workspace(self):
        self.select_workspace()
        self.desktop.nav("Files")
        self.desktop.visible("fixture.txt", "workspace_bound_files", region="content")
        self.workspace_verified = True

    def require_workspace(self):
        if self.workspace_verified:
            return
        try:
            self.select_workspace()
            self.desktop.nav("Agents")
            # Files has its own acceptance row. The mounted Agents directory
            # can corroborate selection after a Files witness fails.
            for label in ("Gate Dialogue", "No agents in this workspace"):
                if self.desktop.locate(label, region="content"):
                    self.desktop.visible(label, "workspace_recovered_in_agents", region="content")
                    self.workspace_verified = True
                    return
            self.desktop.visible("Choose an agent to open its conversation",
                                 "workspace_recovered_in_agents", region="content")
            self.workspace_verified = True
        except GateError as error:
            raise SetupBlocked(f"blocked_workspace_setup_{error}") from error

    def agent(self):
        ui = self.desktop
        ui.nav("Agents")
        ui.click("Gate Dialogue", "agent_choose", region="content")
        ui.visible("Gate History Prompt", "agent_bound_timeline", region="content")
        self.agent_open = True

    def require_agent(self):
        if self.agent_open:
            return
        try:
            self.require_workspace()
            self.agent()
        except SetupBlocked:
            raise
        except GateError as error:
            raise SetupBlocked(f"blocked_agent_setup_{error}") from error

    def history(self):
        ui = self.desktop
        start = len(ui.receipts)
        ui.visible("Gate History Prompt", "history_user", region="content")
        ui.visible("Gate History Reply", "history_assistant", region="content")
        self.daemon.sdk("history")
        self.history_evidence = ui.receipts[start:]

    def prompt(self):
        self.require_agent()
        ui = self.desktop
        try:
            self.history()
        except GateError as error:
            raise SetupBlocked(f"blocked_history_setup_{error}") from error
        if ui.present_now("Gate Live Reply"):
            raise SetupBlocked("blocked_live_marker_present_before_send")
        ui.click_cropped_label("Message the agent", "composer_focus", (20, 800, 240, 35))
        ui.type("Gate Live Prompt")
        ui.visible("Gate Live Prompt", "composer_typed_draft", region="content")
        ui.click_cropped_label("Send", "composer_submit", (1410, 865, 56, 28))
        self.send_clicked = True
        ui.visible("Sent", "composer_ack", region="content", exact=True)
        return self.timeline()

    def timeline(self):
        self.require_agent()
        if not self.history_evidence:
            self.history()
        if not self.send_clicked:
            raise SetupBlocked("blocked_live_prompt_not_submitted")
        ui = self.desktop
        ui.visible("Gate Live Reply", "composer_live_reply", region="content")
        ui.visible("Gate Live Prompt", "composer_live_prompt", region="content")
        self.daemon.sdk("timeline")
        ui.receipts.extend(item for item in self.history_evidence if item not in ui.receipts)
        return "daemon_timeline_contains_exact_user_and_assistant_rows"

    def terminal(self):
        ui = self.desktop
        ui.nav("Terminal")
        ui.visible("Open or create a terminal", "terminal_list_ready", region="content")
        ui.click_cropped_label("New terminal", "terminal_create", (15, 131, 116, 23))
        ui.visible_cropped_label("Close terminal", "terminal_created", (0, 100, 650, 140), mode="11")
        until(lambda: not ui.present_now("Attaching to terminal"), "terminal_attach_finished")
        # The live shell prompt is in the canvas, below the terminal toolbar.
        ui.click_cropped_label("Gate Project", "terminal_focus_prompt", (0, 181, 158, 20))
        # A positive result cannot be confused with command echo.
        ui.type("""printf 'Gate %serminal Out%st\\n' T pu""")
        ui.key("Return")
        ui.visible("Gate Terminal Output", "terminal_output", region="content", exact=True)
        self.daemon.sdk("terminal")
        return "daemon_terminal_capture_contains_exact_output"

    def files(self):
        ui = self.desktop
        ui.nav("Files")
        ui.click("fixture.txt", "file_open", region="content")
        ui.click("Gate File Original", "file_read", region="content")
        ui.replace("Gate File Changed")
        ui.click_cropped_label("Save", "file_save", (0, 65, 1500, 170), mode="11", scale=2,
                               contrast=("-contrast-stretch", "0x2%"))
        path = self.repo / "fixture.txt"
        until(lambda: path.read_bytes() in (b"Gate File Changed", b"Gate File Changed\n"), "file_disk_bytes")
        ui.visible("Gate File Changed", "file_saved_text", region="content")
        return "workspace_file_bytes_verified"

    def changes(self):
        # Create a change fixture even if the file editor is unavailable. Leave
        # branch success for a subsequent clean checkout, as the daemon requires.
        path = self.repo / "fixture.txt"
        path.write_text("Gate Git Difference\n", encoding="utf-8")
        ui = self.desktop
        ui.nav("Changes")
        ui.click("Refresh", "changes_refresh", region="content", exact=True)
        ui.visible("Uncommitted", "changes_scope", region="content")
        ui.visible("fixture.txt", "changes_file", region="content")
        if not ui.present_now("Gate Git Difference"):
            ui.click("fixture.txt", "changes_expand_file", region="content")
        ui.visible("Gate Git Difference", "changes_content", region="content")
        git(self.repo, "restore", "--", "fixture.txt")
        ui.click("Refresh", "changes_clean_refresh", region="content", exact=True)
        ui.visible("No changes against HEAD", "changes_clean", region="content")
        ui.click("main", "changes_branch_picker", region="content")
        try:
            ui.visible("Switch branch", "changes_switch_title", region="content")
            ui.click("gate-side", "changes_choose_branch", region="content")
            until(lambda: git(self.repo, "branch", "--show-current") == "gate-side", "git_head_changed")
        finally:
            # A picker left open after a failed lookup can eat the next route click.
            ui.key("Escape")
        ui.visible("gate-side", "changes_branch_updated", region="content")
        return "git_branch_verified"

    def observe_sdk_value(self, operation, value):
        def observed():
            try:
                self.daemon.sdk(operation, value)
            except GateError:
                return False
            return True

        until(observed, f"daemon_{operation}_{value}")
        self.desktop.receipts.append(f"daemon_{operation}_{value}_observed")

    def settings(self):
        ui = self.desktop
        ui.nav("Settings")
        ui.visible("Host settings", "settings_page_ready", region="content")
        label = "Auto-archive workspaces after merge"
        refresh_x, _ = ui.visible("Refresh", "settings_action_column", region="content", exact=True)
        x, y = ui.visible(label, "settings_toggle_row", region="content")
        self.observe_sdk_value("settings", "false")
        # Full-frame OCR misreads the small Off hint. The enlarged row reads
        # the visible label while the pinned SDK proves its actual value.
        ui.visible_crop("Off", "settings_initial_value", (max(0, x - 150), y - 12, 350, 49))
        ui.click_at(refresh_x, y + 9)
        self.observe_sdk_value("settings", "true")
        ui.visible("Saved on this host", "settings_ack", region="content")
        ui.click("Refresh", "settings_reread", region="content", exact=True)
        x, y = ui.visible(label, "settings_reloaded_label", region="content")
        self.observe_sdk_value("settings", "true")
        ui.visible_crop("On", "settings_reloaded_value", (max(0, x - 150), y - 12, 350, 49))
        return "daemon_config_has_new_value"

    def profile(self):
        ui = self.desktop
        ui.nav("Settings")
        ui.scroll_to("Mock Load Test", "settings_provider_row")
        ui.scroll_to("Gate Profile", "settings_profile_row")
        ui.click_on_row("Gate Profile", "Open profile", "settings_open_profile")
        x, y = ui.scroll_to("Profile name", "settings_profile_label")
        if y > 810:
            ui.scroll_down()
            x, y = ui.visible("Profile name", "settings_profile_label_after_scroll", region="content")
        # The existing row title and the prefilled input both say Gate Profile.
        # Only the latter is below the persistent Profile name field label.
        left = max(0, x - 45)
        ui.click_cropped_label("Gate Profile", "settings_profile_name", (left, y + 18, 260, 28))
        ui.replace("Gate Renamed")
        ui.visible("Gate Renamed", "settings_profile_draft", region="content")
        ui.click_cropped_label("Save name", "settings_save_profile", (left, y + 55, 130, 37))
        ui.visible("Gate Renamed", "settings_profile_updated", region="content", exact=True)
        self.daemon.sdk("profile")
        return "daemon_profile_rename_preserved_other_fields"

    def schedules(self):
        ui = self.desktop
        ui.nav("Schedules")
        ui.click("Gate Schedule", "schedule_open", region="content", exact=True)
        ui.click("Pause", "schedule_pause", region="content", exact=True)
        self.observe_sdk_value("schedule", "paused")
        ui.visible("Paused", "schedule_paused", region="content")
        ui.click("Resume", "schedule_resume", region="content", exact=True)
        self.observe_sdk_value("schedule", "active")
        ui.visible("Active", "schedule_active", region="content")
        ui.click("View runs", "schedule_runs", region="content", exact=True)
        ui.visible("No runs yet", "schedule_empty_history", region="content")
        return "daemon_pause_and_resume_verified"

    def notices(self):
        ui = self.desktop
        ui.nav("Notifications")
        ui.visible("Listening for notifications", "notice_live_subscription", region="content")
        if ui.present_now("Gate Alert"):
            raise GateError("notice_marker_present_before_trigger")
        self.daemon.sdk("notification")
        ui.visible("Gate Alert", "notice_title", region="content")
        ui.visible("Gate Delivery", "notice_body", region="content")
        return "synthetic_provider_turn_triggered_plugin_notice"

    def usage(self):
        ui = self.desktop
        ui.nav("Usage")
        ui.visible("Gate Meter Primary Meter", "usage_primary_account", region="content")
        ui.click("Gate Meter Secondary Meter", "usage_select_account", region="content")
        ui.visible("37% used", "usage_selected_percentage", region="content")
        self.daemon.sdk("usage", "initial")
        # With both reports cached, a selected refresh updates only the
        # secondary value. A repeated screenshot or refresh-all cannot pass.
        (self.plugin / "usage-refresh").touch()
        ui.click("Refresh", "usage_refresh_account", region="content", rightmost=True)
        ui.visible("41% used", "usage_selected_percentage_after_refresh", region="content")
        self.daemon.sdk("usage", "refreshed")
        return "daemon_primary_unchanged_and_secondary_refreshed"

    def plugins(self):
        ui = self.desktop
        ui.nav("Plugins")
        ui.scroll_to("Gate Fixture Plugin", "plugin_locate_installation")
        _, y = ui.visible("Gate Fixture Plugin", "plugin_open_logs_row", region="content")
        # R1e pixels show the control within the row at the right edge, but
        # full-frame OCR missed its small label.
        ui.click_cropped_word("Logs", "plugin_open_logs", (1260, max(0, y - 20), 240, 90))
        ui.visible("Gate Plugin Startup", "plugin_daemon_log", region="content")
        ui.click("Refresh", "plugin_refresh_logs", region="content", exact=True)
        ui.visible("Gate Plugin Startup", "plugin_logs_after_refresh", region="content")
        ui.click_cropped_label("Back to plugins", "plugin_back_inventory", (26, 136, 142, 35))
        # The log page can release the inventory's scroll element.
        ui.scroll_to("Gate Fixture Plugin", "plugin_inventory_restored")
        self.daemon.sdk("plugin")
        return "daemon_plugin_inventory_and_retained_startup_log_verified"

    def reconnect(self):
        ui = self.desktop
        self.daemon.close()
        ui.visible("Reconnecting", "main_disconnected", region="header")
        self.daemon.start()
        if json.loads(self.daemon.sdk("identity")) != self.manager_host:
            raise GateError("daemon_identity_changed")
        ui.visible("Connected", "main_reconnected", region="header")
        ui.visible(self.manager_host["serverId"], "main_identity_after_restart", region="header")
        ui.nav("Projects")
        ui.visible("Gate Project", "main_projects_after_restart", region="content")
        ui.receipts.extend(self.initial_evidence)
        return "credential_free_hello_rejected;private_state_permissions_checked"

    def run_flow(self, index, action):
        dependencies = {
            2: ("seed-host",),
            5: ("seed-agent",), 6: ("seed-agent",), 7: ("seed-agent",),
            11: ("seed-settings",), 12: ("seed-settings",), 13: ("seed-schedule",),
            14: ("seed-agent", "seed-plugin"), 15: ("seed-plugin",), 16: ("seed-plugin",),
        }
        for fixture in dependencies.get(index, ()):
            if fixture not in self.seeded:
                raise SetupBlocked(f"blocked_fixture_{fixture}")
        if index in (5, 8, 9, 10):
            self.require_workspace()
        return action()

    def exercise(self):
        log = self.ledger
        for index, action in (
            (2, self.hosts), (3, self.project), (4, self.workspace), (5, self.agent),
            (7, self.prompt), (6, self.timeline), (8, self.terminal), (9, self.files), (10, self.changes),
            (11, self.settings), (12, self.profile), (13, self.schedules),
            (14, self.notices), (15, self.usage), (16, self.plugins), (1, self.reconnect),
        ):
            log.attempt(index, lambda: self.run_flow(index, action), self.desktop)

    def close(self):
        stop(self.app)
        self.app = None
        self.daemon.close()
        self.peer.close()


def main():
    if len(sys.argv) == 3 and sys.argv[1] == "--bootstrap-failed":
        Ledger(Path(sys.argv[2])).block("pinned_daemon_bootstrap_failed")
        print("flows working 0/17")
        return 1

    fork, scratch, out, private = map(Path, sys.argv[1:])
    ledger = Ledger(out)
    ledger.save()
    interrupted = lambda *_: sys.exit(130)
    signal.signal(signal.SIGTERM, interrupted)
    signal.signal(signal.SIGINT, interrupted)
    try:
        for command in ("xdotool", "import", "convert", "tesseract"):
            if shutil.which(command) is None:
                raise GateError(f"missing_{command}")
        scenario = Scenario(fork, scratch, ledger, private)
        try:
            check_electron(scenario)
            scenario.prepare()
            scenario.exercise()
            run_packaging(scenario)
        finally:
            scenario.close()
    except (GateError, OSError, KeyError, ValueError, subprocess.SubprocessError) as error:
        ledger.block(str(error) if isinstance(error, GateError) else type(error).__name__)
    print(f"flows working {ledger.count()}/{len(FLOWS)}")
    print("See flows.tsv and desktop-packaging.tsv for per-flow status.")
    required_electron = ["electron-source"]
    if os.environ.get("GATE_ELECTRON_RELEASE") or os.environ.get("GATE_BUILD_ELECTRON") == "1":
        required_electron.append("electron-linux-appimage")
    electron_passed = all(ledger.packages[name][0] == "witnessed" for name in required_electron)
    return 0 if ledger.count() == len(FLOWS) and electron_passed else 1


if __name__ == "__main__":
    sys.exit(main())
