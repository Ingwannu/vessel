# macOS Metal observation for the hosted desktop

Public R2 `22db9d528` showed a nonempty Projects row at GPUI prepaint and a
later frame callback in the separate diagnostic launch. The ordinary
window and screen-region images were both nearly flat, while the same-login
AppKit comparison was readable.

The pinned renderer directs drawable and encoding errors through the
`log` facade. Vessel initializes a tracing subscriber in `applog`.
Its native lock has no `tracing-log` bridge and the app installs no
other `log::Log` implementation on this path. The resulting loss of
renderer errors is evidenced in the lock and startup code. The pinned
`gpui-pre-apple` also disables the next-drawable timeout, and its
completion handler only returns instance buffers to their pool. Those
source limits leave silent GPU errors and blocked drawable acquisition
possible. The R2 receipts provide no direct evidence of either one.

## Existing renderer error receipt

Use a fresh conditional fixture with the ordinary artifact and set
`VESSEL_GPUI_MACOS_RENDER_ERRORS=1`. This installs an opt-in app logger for
fixed error categories. Use the tracing target
`vessel_gpui_macos_render_error=info` and the existing protected stderr
transport. An INFO `macOS renderer log bridge` event with
`bridge_ready=true` is required before interpreting a zero-category
sample. Each allowlisted GPUI error becomes a WARN
`macOS renderer category` with `category` and `observed=true`.

The six Metal categories come from `gpui_apple::metal_renderer` in
`gpui-pre-apple` 0.3.10. The CoreVideo setup category uses the pinned
`gpui-pre-macos` 0.3.10 `window.rs:835` callsite, because
`ResultExt::log_err` leaves the target empty for that registry path.
The adapter omits raw errors and leaves ordinary launches untouched.
The fixed categories are:

- `metal_device_list_empty`
- `metal_device_unavailable`
- `metal_color_space_unavailable`
- `metal_layer_absent`
- `metal_next_drawable_unavailable`
- `metal_encode_failed`
- `macos_display_link_start_failed`

The regular app has no completion or presentation receipt. If the
categories and the same-login CAMetalLayer reference still leave the
boundary unresolved, use the private diagnostic bundle below.

## Prepare a separately verified diagnostic bundle

From the same source checkout and macOS job that made the ordinary
package, call:

```bash
spikes/release/paseo-desktop/build-macos-metal-diagnostic.sh \
  ORDINARY_PACKAGES NEW_DIAGNOSTIC_OUTPUT GPUI_APPLE_CRATE ORDINARY_MANIFEST_SHA256
```

Use the already populated Cargo cache to supply
`gpui-pre-apple-0.3.10.crate`. The SHA-256 pins are:

| Input | SHA-256 |
| --- | --- |
| Apple renderer archive | `e97cd068d8134b4e073321b946491760aa1e4511e486084a92e73b9174bff78a` |
| Renderer overlay | `28d290fc9b0169a7f31b3e9dd50358692d71d6cabe5d832b964e2bdded6ca6ed` |

The build rechecks the ordinary source, manifest and ZIP before copying a
tracked source snapshot. It applies one exact patch to the verified Apple
package in scratch. It removes only that registry package's location and
checksum from the copied lock, which Cargo requires for a path override.
Every other resolution stays locked. It reuses the ordinary embedded font
inputs and builds offline in a private target. The re-signed bundle changes
only its executable and signature. The original filename and app identity
stay the same to reuse the fresh-profile fixture. Keep the result in its
separate output directory and only admit it to the diagnostic follow-up.

The separate `SHA256SUMS` covers the diagnostic ZIP and `build.txt`. The
metadata carries `source_commit`, `build_label`, `variant=metal-diagnostic`,
`ordinary_manifest_sha256`, `apple_registry_sha256`, and
`apple_overlay_sha256`. Require each value when admitting the shadow.
Keep the original acceptance receipt and exit independent.

## Read the shadow receipt

Set `VESSEL_GPUI_MACOS_METAL_DIAGNOSTICS=1` and
`VESSEL_GPUI_MACOS_FRAME_DIAGNOSTICS=1` on the fresh shadow process. Permit
the fixed tracing targets `vessel_gpui_macos_metal`,
`vessel_gpui_macos_render_error`, and `vessel_gpui_macos_frame` on protected
stderr. Use an external timeout since the unmodified drawable call can
block. Record only the known fields and discard the temporary log with the
isolated fixture.

The INFO `macOS Metal observation` provides `frame`, `stage`, and
`observed=true`. Each of `initial` and `project` chooses at most one
actual renderer draw. The `project` cohort arms at the Projects list's
nonempty row prepaint in the normal GPUI frame. It observes the first
renderer call after that point without scheduling a new draw.

- `draw_entered`, `viewport_nonempty`, `scene_nonempty`,
  `scene_has_quads`, `scene_has_glyph_sprites`
- `next_drawable_entered`, `drawable_acquired`, `drawable_unavailable`
- `encode_succeeded`, `encode_failed`, `submitted`
- `command_completed` or `command_error`
- `present_callback` and `presented`. The latter needs a finite positive
  Metal `presentedTime` inside the actual callback.

Compare the booleans by cohort. Callback and submission log ordering may
vary by thread. The draw path uses its existing command buffer and layer.
The probe adds no wait, GPU readback, retry, or visual capture. Even a
confirmed presentation is a drawable-lifecycle witness. Captured pixels,
project click and URI still have their own ordinary gate.
