# Installed macOS frame diagnostic

The hosted AppKit reference rendered readable text while the installed GPUI
window still yielded no OCR. This probe measures whether the app builds a
real Projects row and whether macOS delivers subsequent frame requests.
It uses the existing GPUI prepaint and one-shot next-frame callbacks, so it
can run in the same installed binary without changing its scene, layout,
GPU dependencies or ordinary capture assertions.

Start the macOS binary with `VESSEL_GPUI_MACOS_FRAME_DIAGNOSTICS=1`.
The variable is read once per process. The diagnostic is off by default
and compiled only on macOS. It uses the existing app logger at
`~/Library/Logs/Vessel/vessel.log`. Its tracing target is
`vessel_gpui_macos_frame`. Each of these fixed stages has a single
`observed=true` event at most.

| Stage | Evidence |
| --- | --- |
| `window_root_ready` | The open-window closure finished setting up the real root. |
| `window_opened` | GPUI returned successfully from window open, after its initial CPU scene draw. |
| `window_frame_callback` | The frame pump delivered the callback scheduled during setup. |
| `project_list_applied` | The Projects page applied a current-generation directory response. |
| `project_row_built` | The Projects view built at least one actual directory row. |
| `project_row_prepainted` | GPUI prepainted the real list's children and reported a nonempty row size. |
| `project_frame_callback` | The frame pump delivered the callback scheduled during row prepaint. |

The pinned core drains `on_next_frame` callbacks before deciding whether
to draw or present on that tick. These events measure the frame pump and
prepaint. The existing release configuration exposes no CPU present
receipt, so the diagnostic has no such stage. The probe does not call
`refresh`, request an animation frame, or inspect text, paths, geometry
values or pixels. Registering the two one-shot callbacks may create frame
demand. A diagnostic result must remain separate from the original
visual result.

The ordinary hosted suite leaves the variable unset. If both captures of
the same foreground window fail to show the project, the driver saves the
ordinary receipt and completes its cleanup before the diagnostic launch.
It reinstalls the same manifest-verified bundle and seeds a fresh isolated
daemon. Launch Services starts a new process with the variable set and
routes its stderr to a private file. The driver reads a bounded amount of
the dedicated trace target and closes the exact process, removes the
bundle and confirms daemon cleanup. The diagnostic receipt is bound to the
ordinary receipt's SHA-256. The public summary emits the seven allowlisted
booleans. The original project and pointer witnesses determine the exit
status.
