"""Parse only the installed app's explicitly opted-in frame events."""

import re

FRAME_DIAGNOSTICS_ENV = "VESSEL_GPUI_MACOS_FRAME_DIAGNOSTICS"
RENDER_ERRORS_ENV = "VESSEL_GPUI_MACOS_RENDER_ERRORS"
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
RENDER_ERROR_CATEGORIES = (
    "metal_device_list_empty", "metal_device_unavailable", "metal_color_space_unavailable",
    "metal_layer_absent", "metal_next_drawable_unavailable", "metal_encode_failed",
    "macos_display_link_start_failed",
)

LOG_LIMIT = 64 * 1024
ANSI_COLOR = re.compile(rb"\x1b\[[0-9;]*m")
FRAME_EVENT = re.compile(
    rb'^\S+\s+INFO\s+vessel_gpui_macos_frame: macOS frame observation stage=("?)([a-z_]+)\1 observed=true$'
)
RENDER_BRIDGE_EVENT = re.compile(
    rb"^\S+\s+INFO\s+vessel_gpui_macos_render_error: macOS renderer log bridge bridge_ready=true$"
)
RENDER_ERROR_EVENT = re.compile(
    rb'^\S+\s+WARN\s+vessel_gpui_macos_render_error: macOS renderer category category=("?)([a-z_]+)\1 observed=true$'
)


def collect_log(log, stages, renderer_errors):
    with log.open("rb") as stream:
        content = stream.read(LOG_LIMIT + 1)
    if len(content) > LOG_LIMIT:
        return
    for line in content.rpartition(b"\n")[0].splitlines():
        line = ANSI_COLOR.sub(b"", line)
        event = FRAME_EVENT.fullmatch(line)
        if event:
            stage = event[2].decode("ascii")
            if stage in FRAME_STAGES:
                stages.add(stage)
        if RENDER_BRIDGE_EVENT.fullmatch(line):
            renderer_errors["bridgeReady"] = True
        error = RENDER_ERROR_EVENT.fullmatch(line)
        if error:
            category = error[2].decode("ascii")
            if category in RENDER_ERROR_CATEGORIES:
                renderer_errors["categories"][category] = True
