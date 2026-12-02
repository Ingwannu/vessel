"""Parse only the installed app's explicitly opted-in frame events."""

import re

FRAME_DIAGNOSTICS_ENV = "VESSEL_GPUI_MACOS_FRAME_DIAGNOSTICS"
RENDER_ERRORS_ENV = "VESSEL_GPUI_MACOS_RENDER_ERRORS"
METAL_DIAGNOSTICS_ENV = "VESSEL_GPUI_MACOS_METAL_DIAGNOSTICS"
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
SHADOW_RECEIPT = "macos-metal-shadow-diagnostic.json"
SHADOW_PROVENANCE = {
    "variant": "metal-diagnostic",
    "apple_registry_sha256": "e97cd068d8134b4e073321b946491760aa1e4511e486084a92e73b9174bff78a",
    "apple_overlay_sha256": "28d290fc9b0169a7f31b3e9dd50358692d71d6cabe5d832b964e2bdded6ca6ed",
}
METAL_COHORTS = ("initial", "project")
METAL_STAGES = (
    "draw_entered", "viewport_nonempty", "scene_nonempty", "scene_has_quads", "scene_has_glyph_sprites",
    "next_drawable_entered", "drawable_acquired", "drawable_unavailable", "encode_succeeded", "encode_failed",
    "submitted", "command_completed", "command_error", "present_callback", "presented",
)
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
METAL_EVENT = re.compile(
    rb'^\S+\s+INFO\s+vessel_gpui_macos_metal: macOS Metal observation frame=("?)(initial|project)\1 '
    rb'stage=("?)([a-z_]+)\3 observed=true$'
)


def collect_log(log, stages, renderer_errors, metal_stages=None):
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
        if metal_stages is not None:
            metal = METAL_EVENT.fullmatch(line)
            if metal:
                stage = metal[4].decode("ascii")
                if stage in METAL_STAGES:
                    metal_stages[metal[2].decode("ascii")].add(stage)
