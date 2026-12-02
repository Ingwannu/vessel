"""Parse only the installed app's explicitly opted-in frame events."""

import re

FRAME_DIAGNOSTICS_ENV = "VESSEL_GPUI_MACOS_FRAME_DIAGNOSTICS"
FRAME_STAGES = (
    "window_root_ready",
    "window_opened",
    "window_frame_callback",
    "project_list_applied",
    "project_row_built",
    "project_row_prepainted",
    "project_frame_callback",
)
FRAME_RECEIPT = "macos-frame-diagnostic.json"

LOG_LIMIT = 64 * 1024
ANSI_COLOR = re.compile(rb"\x1b\[[0-9;]*m")
FRAME_EVENT = re.compile(
    rb'^\S+\s+INFO\s+vessel_gpui_macos_frame: macOS frame observation stage=("?)([a-z_]+)\1 observed=true$'
)


def observed_stages(log):
    with log.open("rb") as stream:
        content = stream.read(LOG_LIMIT + 1)
    if len(content) > LOG_LIMIT:
        return set()
    seen = set()
    for line in content.rpartition(b"\n")[0].splitlines():
        event = FRAME_EVENT.fullmatch(ANSI_COLOR.sub(b"", line))
        if event:
            stage = event[2].decode("ascii")
            if stage in FRAME_STAGES:
                seen.add(stage)
    return seen
