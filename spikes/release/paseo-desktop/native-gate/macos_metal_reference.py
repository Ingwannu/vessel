"""Fixed input phases and output fields for the same-login Metal control."""

import json

PHASES = (("red_first", "red"), ("blue", "blue"), ("red_second", "red"))
SETUP_FLAGS = ("sameMainDisplay", "device", "layer", "queue")
PHASE_FLAGS = ("requested", "drawableAcquired", "commandCommitted", "commandCompleted",
               "presentCallback", "drawablePresented", "stableColor")
FAILURES = ("metal_reference_setup_wait", "metal_reference_setup_unavailable", "metal_reference_capture",
            "metal_reference_sample_points", "metal_reference_sample_result", "metal_reference_phase_wait",
            "metal_reference_display_changed",
            "drawable_unavailable", "command_unavailable", "encoder_unavailable", "command_failed",
            "macos_region_window_changed", "macos_region_integral_bounds", "macos_region_outside_main_display",
            "macos_region_png", "macos_region_display_scale")


def read_state(path):
    try:
        with path.open("rb") as source:
            body = source.read(4097)
    except FileNotFoundError:
        return None
    if len(body) <= 4096:
        state = json.loads(body)
        if isinstance(state, dict):
            return state
    return None
