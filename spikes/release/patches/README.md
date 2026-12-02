# GPUI compatibility source

The native and release manifests pin two GitHub forks. The GPUI core and
platform packages come from [Ingwannu/zed](https://github.com/Ingwannu/zed).
The editing engine and component layer come from
[Ingwannu/gpui-kit](https://github.com/Ingwannu/gpui-kit).
The descriptions below document the compatibility changes that existed at
the time of extraction. Each fork retains the original Apache-2.0
license and notices on modified files.

| Fork | Upstream snapshot | Dependency revision |
| --- | --- | --- |
| Zed GPUI | [`08cbb88`](https://github.com/zed-industries/zed/commit/08cbb88a152c3751a43e853425a70e9f631a5918) | [`6698ebf0`](https://github.com/Ingwannu/zed/commit/6698ebf0bcad72cca75d58c8fbf7462b22ca979d) |
| GPUI Kit | [`99576db`](https://github.com/longbridge/gpui-kit/commit/99576db58ec8103417c41a092e891b4022d24e7e) | [`346389631`](https://github.com/Ingwannu/gpui-kit/commit/346389631c3183222c194ecd90b76cdc153d65a2) |

## Decision

- Purpose. Keep the patched toolkit out of Vessel's source tree while
  preserving the platform and editor behavior the app depends on.
- Constraints. Cargo must resolve a single `gpui-pre` and a single
  `gpui-base` for the native workspace. Patching just the app's direct
  edges would let the published component pick a different core or
  editor. The protocol and root workspace need no GPUI changes.
- Alternatives. Registry-only resolution drops the patches.
  Per-machine paths would change the build inputs outside the lock.
- Choice. Both workspaces pin core and the platform facade directly
  to the same Zed revision. The matching workspace-level
  `[patch.crates-io]` entries unify registry callers and select the
  Linux and Windows backends from that revision too. Native uses one
  Kit revision for the editing engine and its component layer. The
  consumer packages retain their published names and versions.
- Consequences. Both workspaces fetch Git sources at the recorded
  revisions. The registry retains the other compatible GPUI siblings.
  The component resolves its base, macros and assets as members of the
  same Git workspace.
  Release archives include the two original Apache-2.0 texts.

| Package | Native resolution | Release resolution |
| --- | --- | --- |
| `gpui-pre` 0.3.10 | Fork | Fork |
| `gpui-pre-linux` 0.3.10 | Fork | Fork |
| `gpui-pre-windows` 0.3.10 | Fork | Fork |
| `gpui-base` 0.8.1 | Fork | Outside this graph |
| `gpui-pre-platform` 0.3.10 | Fork | Fork |
| `gpui-component` 0.8.1 | Fork | Outside this graph |
| `gpui-component-macros`, `gpui-kit-assets` 0.8.1 | Fork through Component | Outside this graph |

The platform facade uses the core and selects the Linux or
Windows backend for those targets. Its other backends and GPUI siblings
retain their registry entries. Component and Vessel's kit share the
patched base and core in the native workspace. The release `hello`
direct core requirement and the facade's and backends' core requirements
resolve to that same Zed package. The facade uses the published package
contents at the same fork revision. The updater, log and feed tool stay
independent of GPUI.

The Zed compatibility packages use the published `gpui-pre` names and
versions. Zed's application workspace declares `gpui` 0.2.2 and sibling
crates with workspace path edges. Their manifests would pull a different
core into the graph and could introduce separate Git dependencies such
as Zed's WGPU pin. The compatibility manifests keep the registry edges
to the published macros, renderer and backends. The Kit
workspace's core requirement stays on the registry edge that the
native workspace patches. The current consumer graph has no second
registry entry for the Kit macros and assets.

## Fetching the pinned sources

Cargo fetches the two forks by HTTPS at the full revisions in the
manifests and lockfiles. The repository's native CI uses the checked-in
locks for Clippy and tests, as the release builders do for compilation.
A cold CI or release worker needs GitHub and registry access before cache
setup or Cargo runs. Public fetch preserves ADR 0099's compiler
environment.

Keep pin changes to the selected packages. Before landing a pin change,
the combined gate checks both locked resolves, including that each
workspace has a single `gpui-pre` and native has a single `gpui-base`.
The Zed adapters retain the versioned registry edges that the workspace
patch replaces. Direct Zed workspace path or Git edges could pull extra
packages or a second source for shared types.

The existing Linux system libraries, fonts, Windows SDK and shader
compiler remain build inputs. For cross-compiling, `build.sh` still sets
`GPUI_FXC_PATH` to the existing Wine wrapper. The Zed fork retains the
shader inputs and Cargo-target selection.

## `gpui-pre-windows` 0.3.10

Upstream: the `gpui-pre` snapshot of Zed's `gpui_windows` (zed@08cbb88),
Apache-2.0 (`LICENSE-APACHE` beside it). The `.crate` it was taken from
had SHA-256
`80670f987b920fba019917b2e222ecf2b377f2a6d77872010c7d284c235837b3`.
Removed from the copy: its `Cargo.lock` (unused for a dependency).

Changed: `build.rs`, and three call sites of Direct Manipulation in
`src/window.rs` and `src/events.rs` (the second change, below); added
`src/environment.rs` and its module and export lines in
`src/gpui_windows.rs` (the sixth).

### 1. `build.rs`: shaders compiled for the target, not the host

- Purpose: build the Windows app on Linux (and so on any CI machine),
  with the shaders compiled at build time as a Windows build compiles
  them.
- Upstream's constraint: the script decides whether to compile the HLSL
  shaders with `#[cfg(target_os = "windows")]` and
  `#[cfg(debug_assertions)]`. In a build script those are the machine
  the script runs on, not the target. Built on Linux for Windows in
  release, it compiled nothing, and the crate's
  `include!(concat!(env!("OUT_DIR"), "/shaders_bytes.rs"))` then failed:

  ```
  error: couldn't read `.../gpui-pre-windows-.../out/shaders_bytes.rs`: No such file or directory (os error 2)
      --> .../gpui-pre-windows-0.3.10/src/directx_renderer.rs:1869:5
  ```

  A debug build does not need them at build time, but compiles them at
  run time from the crate's source path on the build machine, so a debug
  `.exe` draws nothing anywhere else.
- Alternatives:
  1. Build on Windows only (a CI runner). Works, and is what CI does
     (`../ci/`); but then no Windows build can be made between pushes,
     and the owner's feedback loop waits on CI.
  2. Precompiled shader bytes checked in. The bytes would have to be
     regenerated by hand at every GPUI move, and nothing would check
     that they match the source.
  3. A compiler native to Linux. DXC emits DXIL (Direct3D 12) only; the
     renderer is Direct3D 11 and needs DXBC. vkd3d's HLSL compiler is a
     reimplementation whose output can differ from Windows'.
  4. **This change**: ask Cargo for the target (`CARGO_CFG_TARGET_OS`,
     `CARGO_CFG_DEBUG_ASSERTIONS`), and on a host other than Windows take
     the compiler only from `GPUI_FXC_PATH`. Vessel points that at
     `../tools/fxc-wine`, which runs Microsoft's own `fxc.exe` with the
     SDK's `d3dcompiler_47.dll` under wine.
- Why 4: the same compiler and flags as a Windows build, so the same
  bytes; the change is a few lines in one file and does not touch the
  crate's code.
- Cost: wine and the two SDK files on the build machine
  (`../tools/setup-windows-cross.sh` fetches them); this copy moves with
  every GPUI pin (re-copy the new version, re-apply the change, which is
  the diff of `build.rs` against the published one). On a Windows host
  the script behaves as upstream's.

### 2. Direct Manipulation is optional

- Purpose: open the window where Direct Manipulation (the Windows API
  behind a precision touchpad's smooth panning and pinch) cannot start,
  instead of failing it; here, so the Windows build can be run and seen
  drawing under wine on Linux, the only Windows this machine has.
- Upstream's constraint: `WindowsWindowState::new` creates the handler
  with `?`, so any failure ends the window. Wine 9.0 implements the API
  as stubs (its trace prints `fixme:manipulation` for
  `ActivateConfiguration`, `SetViewportOptions`, `SetViewportRect` and
  `Activate`), a later call answers `E_NOTIMPL`, and every window failed:

  ```
  vessel-hello: no window: initializing Direct Manipulation: Not implemented. (0x80004001)
  ```

- Alternatives: run the Windows build only on Windows (no evidence of a
  drawn frame before the owner installs it); a stand-in for the API
  under wine (a COM server of our own, test-only); a test-only feature
  of this copy (then the binary run is not the binary shipped).
- Choice: the handler is an `Option`, created with `.log_err()`; the
  three places that use it skip it when absent. Marked `MODIFIED by
  Vessel` in both files.
- Why: on a Windows where Direct Manipulation works, nothing changes;
  where it does not, the window opens and scrolls by the wheel messages
  it always receives; and the build that runs under wine is the build
  that ships.
- Cost: a second change to carry at every GPUI pin; a Windows where it
  fails now loses touchpad gestures quietly (an error in the log)
  instead of not starting.

### 6. Telling running programs the environment changed

- Purpose: after the app adds its command-line tool's directory to the
  user's `PATH` (`HKEY_CURRENT_USER\Environment`, ADR 0094's packaging,
  track W19b), a terminal the person opens next must find `vessel`.
  Windows starts programs with Explorer's copy of the environment, and
  Explorer rereads it only when told: Windows' own settings broadcast
  `WM_SETTINGCHANGE` with `"Environment"` after an edit.
- Constraint: the broadcast is a Win32 call
  (`SendMessageTimeoutW(HWND_BROADCAST, …)`), so `unsafe`; the app's
  workspace forbids `unsafe_code`, and this crate already holds the
  app's Win32 calls behind safe functions.
- Alternatives:
  1. A small crate of the app's own that allows `unsafe`: a new
     workspace member with its own lint exception, for one call.
  2. Running `setx` or PowerShell to do the write and the broadcast: a
     console process, a quoting surface, and `setx` cuts values at 1024
     characters.
  3. **This change**: `broadcast_environment_changed()` in a file of its
     own, exported from the crate root with
     `ENVIRONMENT_BROADCAST_TIMEOUT` (5 s) and a typed
     `EnvironmentBroadcastError` (`TimedOut`, `Failed(windows::core::Error)`).
     `SMTO_ABORTIFHUNG` skips a hung window, so the call cannot wait on
     it forever; nothing in it panics.
- Why 3: one safe function beside the crate's other Win32 calls, no new
  crate or lint exception, and no change to upstream's own files beyond
  two lines in the crate root.
- Cost: a third change to carry at every GPUI pin (the new file copies
  over; re-add the two lines). The call waits for the windows' answers,
  so the caller runs it off the UI thread.
- Checked: compiled for `x86_64-pc-windows-msvc` with `cargo xwin check`;
  its behaviour on Windows (a new terminal finding the new `PATH`) is
  still to be shown on a Windows machine.

To see the changes: unpack the published `.crate` and `diff -ru` it
against `gpui-pre-windows/` (only `Cargo.lock` is missing on this side).

## `gpui-pre-linux` 0.3.10

Upstream: the `gpui-pre` snapshot of Zed's `gpui_linux` (zed@08cbb88),
Apache-2.0 (`LICENSE-APACHE` beside it). The `.crate` it was taken from
had SHA-256
`7c6ffd2dce7b75cce0bb3382994912f84c2a05389a4a236bb8bd72cb098fc083`.
Removed from the copy: its `Cargo.lock` (unused for a dependency).

Changed: `src/linux/x11/client.rs`, `src/linux/x11/xim_handler.rs` and
`src/linux/system_notifications.rs`, each marked `MODIFIED by Vessel` at
the top and `Vessel patch` at each change. Added: `tests/fake_notifyd.py`,
the test server of change 16 (`ADDED by Vessel` at its top).

### 3. One XIM input context per window

- Purpose: Hangul (and any input method with an on/off state) stays on
  in Vessel's window across a switch of windows. Before this, a person
  who turned Hangul on in Vessel, went to another window and came back
  typed Latin letters while the input method's indicator still said
  Hangul (`gksrmf` for 한글): the defect reported as "Hangul does not
  compose on X11" (track G1, 2026-11-13).
- Upstream's constraint: on every `FocusIn` the X11 client's
  `enable_ime` asked the input method for a new input context
  (`create_ic`) and never destroyed the old one nor used XIM's focus
  requests. An input method keeps its on/off state per input context
  (fcitx5's default, `ShareInputState=No`), and a new context starts
  off. Measured in G1's harness (a private Xvfb, fcitx5 5.1.7 with
  Hangul over XIM): on, other window, back, typed `gksrmf` → `gksrmf`.
- Alternatives:
  1. Ask people to share the input state across contexts in their input
     method's settings (fcitx5 `ShareInputState=All`). It is theirs to
     set, not the app's, changes every other program too, and nothing
     tells them to.
  2. Destroy the old context and make a new one each time. The state is
     lost the same way.
  3. **This change**: the XIM handler remembers each window's context
     (made the first time the window has the focus); `FocusIn` focuses
     it again (`XIM_SET_IC_FOCUS`) and `FocusOut` unfocuses it
     (`XIM_UNSET_IC_FOCUS`), which is what XIM's focus requests are for.
- Why 3: the input method sees one context per window for the window's
  life, as with any other X client, so its state is the window's; the
  change is a map and two requests, in the two files that handle XIM.
- A syllable half typed when the window loses the focus: upstream reset
  the context (`XIM_RESET_IC`), which threw it away. Now the context is
  only unfocused and the input method decides. fcitx5 commits it when it
  lets the app draw the composition (`UseOnTheSpot=True`: its log shows
  `XIM commit: 하` right after `XIM_UNSET_IC_FOCUS`, and the field keeps
  하 once); in its default style, where fcitx5 draws the composition in
  its own popup, it drops it, as it does for any XIM program (xterm too):
  the app never had that text, so it cannot keep it. Upstream deleted
  the marked text in the field on `FocusOut` and still does (the
  committed text replaces it).
- Cost: a third change to carry at every GPUI pin (re-copy, re-apply
  the diff of the two files). A window's context is not destroyed when
  the window closes (one small entry in the input method per window
  opened; the app opens few).
- Verified on a debug build with track G1's harness (a private Xvfb, a
  private D-Bus session, fcitx5 5.1.7 with Hangul over XIM, keys by
  xdotool), in both fcitx5 styles; captures are local, not committed:

  | Step | Before (upstream) | After |
  |---|---|---|
  | Hangul on, other window, back, type `gksrmf` | `한글 gksrmf` | `한글 한글` (both styles) |
  | `gk` (하 composing), other window, back, `s` | 하 lost | on-the-spot: 하 kept once, then ㄴ composes; default: 하 dropped by fcitx5 (above) |
  | `gk`, a click in the field, `s` | (Hangul already off) | on-the-spot: 하 kept, then ㄴ; default: composes on to 한 |

- Wayland is not changed: the pinned crate's `zwp_text_input_v3` client
  composes in place (sway nested on Xvfb, fcitx5 over input-method-v2:
  한그 drawn with the syllable underlined, then 한글 committed).

### 16. A tag replaces its notification on Linux, and dismiss closes it

- Purpose: the app gives each (machine, session, kind) one tag
  (ADR 0114), so a session that finishes twice shows one notification,
  as on Windows, and a notice the app has read leaves the shade.
- Upstream's constraint: `show` never set the D-Bus `replaces_id`, so the
  same tag showed a second notification; and `dismiss` did nothing,
  because `wait_for_action` consumes notify-rust's handle, which is the
  only way to call `CloseNotification` (it has no close by id). Seen in
  impl U's ADR 0114 proof: the stand-in server recorded `replaces: 0` for
  the same session and kind (TRACKER 818).
- Alternatives:
  1. Call `CloseNotification` through another D-Bus client (`ashpd`'s
     `zbus`, or a direct `zbus`): `ashpd` is optional in this crate (the
     `x11`/`wayland` features), and a direct dependency changes the lock.
  2. Wait with notify-rust's `handle_action(id)`: it opens a connection
     per call and unwraps its errors (a panic in the waiter thread).
  3. **This change**: the thread that shows a notification records its
     id and keeps its handle in a map by tag, shared with `show` and
     `dismiss`; it waits with `wait_for_action_async(&self)`, so the
     handle stays usable. `show` passes the tag's id as `replaces_id`;
     `dismiss` takes the handle and calls `close_async`
     (`CloseNotification`) on its own thread.
- Why 3: the same crate, connection and handle as upstream; no new
  dependency or lock change; the change is one file.
- Duplicate answers: a server that replaces keeps the id, so the old
  notification's waiter and the new one's both hear the id's signals.
  The newer `show` marks the older one superseded (same id only), and a
  superseded waiter does not answer, so one click gives one response. A
  server that returns a new id instead leaves two notifications on
  screen, and both still answer (same tag either way).
- Limits: a `show` before the previous one's `Notify` returned does not
  know its id and shows another; a `dismiss` in that window closes
  nothing. The app shows one notice per transition, seconds apart.
- Cost: one more file to re-apply at every GPUI pin; a replaced
  notification's waiter thread lives until that id closes or is clicked.
- Verified: `cargo test --locked -p gpui-pre-linux --lib --
  system_notifications` (run on the gate VM). It starts a private
  `dbus-daemon` and the stand-in server, and a child run of the test
  binary on that bus shows tag a twice, clicks it, then shows tag b and
  dismisses it. The server's record: `id 1 replaces 0`, `id 1 replaces 1`,
  `id 2 replaces 0`, `closed 2`. The click gives exactly one response.
  Needs `dbus-daemon`, `dbus-send` and Python's `dbus` and `gi` there.

### Linux notification sound ownership

The Linux adapter requests `suppress-sound=true` because Vessel plays its
notification tone through the separate app audio path. This carries the
earlier hint from `c7d29c2c6` onto the current tagged notification builder.
The existing private D-Bus regression checks the hint on new and replaced
banners. The check exercises the transport and uses no audio device.

## `gpui-base` 0.8.1

Upstream: gpui-kit's input base (`longbridge/gpui-kit`), Apache-2.0
(`LICENSE-APACHE` beside it). The `.crate` it was taken from had SHA-256
`d862bc8f2e27710039013d075ac4995892e9687ff207fa530f880cbcd513936f`.
Removed from the copy: its
`Cargo.lock` (unused for a dependency). Only the app's workspace
(`spikes/native`) uses it.

Changed: `src/input/base/blink_cursor.rs` (change 4),
`src/input/base/state.rs` (changes 7 and 9), the drawing files listed
under change 7, and the `src/text` files listed under changes 14 and 15,
marked `MODIFIED by Vessel` at the top and `Vessel patch` at each change.

### 14. Optional image activation in the existing text engine

- Purpose: Paseo opens an unlinked assistant markdown image in its image viewer.
  The pinned TextView only handled images already wrapped in hyperlinks.
- Choice: add optional `TextView::on_image_click` and the matching editor-host
  setter, copied through TextViewState into NodeContext. Existing plain-image
  and mixed inline-flow elements share `text/image_activation.rs`; image layout,
  source selection, retained parsing, find highlighting and resource resolution
  are unchanged. A host handler owns image activation, including linked images;
  without one, existing linked-image behavior remains.
- Why: a second renderer or rewriting image markdown into links would change
  source ranges and selection. The callback lets the app use its authorized
  acquisition and shared lightbox while the same image element keeps its atom.
- Changed files: `text/{mod,text_view,state,node,inline_flow,editor_host}.rs` and
  the new private `text/image_activation.rs`. No default URL or file opening is
  added for unlinked images.
- Check: kit `chat_markdown::actions::image_tests` covers plain images, mixed
  inline-flow images and linked images with a host handler, plus absence of a
  handler. These tests passed in Kit run `wp-composer-copy-diagnostic-20261115T141044Z-40aaab5d` (195/0 overall); no visual approval is implied.

### 15. Optional inferred text links without source rewriting

- Purpose: Paseo `components/markdown/source.ts:12-55` recognizes file tokens in
  prose and complete inline code, then `assistant-file-links/parse.ts:598-646`
  classifies the target. A custom Markdown inline atom would remove ordinary
  partial selection from those tokens.
- Choice: a typed `InlineLinkRecognizer` function produces validated UTF-8
  ranges which become existing paragraph link marks. It skips explicit links
  (including reference/inline-HTML groups) and fenced code. Equivalent function
  registrations keep the existing parsed document. No text or source segment is
  rewritten; inferred marks do not generate new link syntax during source copy.
- Provenance: the optional `on_link_activate` callback distinguishes authored
  hrefs from inferred Text/Code, preserving literal percent bytes in filenames.
  Existing `on_link_click` signatures remain compatible and receive the same URL.
- Changed files: private `text/inline_links.rs`, extension configuration, Markdown
  parsing, existing link marks/copy, and existing inline/image activation adapters.
  The native kit tests partial selection across a recognized token, source-to-find
  offsets, authored-link priority, and fenced-code exclusion. They passed in the same exact40aa Kit run; strict and later source checks remain separate.
- Compatibility: the kit calls the same Base TextView directly because the pinned
  Component facade does not forward these optional callbacks. The existing
  `TextViewDefaults::style` accessor is public so kit refinements start from the
  exact Component-installed theme, preserving its colors and table geometry.
  This adds no renderer, state owner, theme adapter, or dependency.
- Recognized marks are made disjoint with the renderer's existing highlight
  sweep before source selection walks them. Otherwise a code/emphasis mark and
  its overlapping inferred link copy the same bytes twice. The highlight sweep
  is extracted generically with its body unchanged; marks without inferred
  links keep the original parser path and original source segments.

- Code-aware copy queries the same parsed selection through
  `TextViewState::selected_code_text()`. Inline code and fenced code use their
  existing marks/blocks; mixed prose and multiple code regions retain Markdown.
  This avoids a second fence scanner disagreeing with the renderer (including
  longer fences containing shorter backtick runs). The kit's window aggregator
  still owns selections across messages. Regression coverage is in
  `chat_markdown::actions::link_tests::code_copy_uses_parsed_inline_and_fenced_regions`.
  `text::trim_code_line_breaks` is the one shared LF/CRLF+ASCII-indentation
  cleanup for this query and the kit's existing code-copy button. It implements
  Paseo `assistant-selection-copy/markup.ts:12-19` and
  `components/highlighted-code-block.tsx:95`: keep leading indentation, interior
  newlines and trailing spaces on a nonempty line; remove only final line breaks
  and indentation after them. No regular-expression dependency is introduced.

### 4. A steady caret while motion is held

- Purpose: a focused text field costs nothing while nothing changes.
  The caret's blink notified the field every 500 ms, and the shell is
  one GPUI view, so each blink redrew the whole window: on 0.0.0.0.14 on
  a software renderer about 31 % of a core at 1280 × 800 and 62 % at
  1920 × 1200, the whole time a person is on the new-session screen
  (the coordinator's measure, 2026-11-14). The owner's word 39 asks
  that nothing animate continuously and that reduced motion, the app's
  Animations setting off and a software renderer give the end state at
  once.
- Upstream's constraint: `BlinkCursor` is private to the crate
  (`pub(crate)`) and reads no setting; every field's state starts it on
  focus and on window activation and restarts it 300 ms after each key.
  The app cannot stop it from outside.
- Alternatives:
  1. The app's own text fields. Months of work (gpui-base's input is
     the editor: selection, IME, undo, wrapping).
  2. Hiding the field's caret and drawing the app's own. The field
     would still be notified every 500 ms, which is the cost.
  3. Caching the composer's view so a blink redraws only it. GPUI still
     presents the whole window each frame, and on a software renderer
     presenting is the cost.
  4. **This change**: `BlinkCursor::blink` reads GPUI's
     `App::reduce_motion` and, when it is set, shows the caret and
     schedules no next blink. The app already sets that one flag for
     every reason motion is held (`spikes/native/app/src/motion.rs`).
- Why 4: one condition in the one function that schedules blinks; no
  new API to carry, and the caret follows the same flag as every other
  motion in the app. When the flag clears, the next focus, key or window
  activation blinks again.
- Cost: a fourth change to carry at every gpui-kit pin (re-copy the new
  version, re-apply the diff of the one file). The crate is 5 MB of
  source in the repository.
- Checked: the kit's test
  `field::form_tests::the_caret_is_steady_while_motion_is_held` (a
  focused composer in an active test window: notified at least three
  times in 3 s with motion, never with motion held). The CPU measures
  before and after are in `docs/plans/backend-m12-effort-slider.md`,
  "Known costs".

### 7. Optional mapped line presentation on the existing editor

- Purpose: readonly diff cells keep source-editor selection, clipboard and
  wrapping while showing old/new source numbers and semantic row backgrounds.
- Constraint: automatic buffer line numbers and an opaque fixed gutter cannot
  be changed by an outer list/overlay. Styled list rows have no shared editor
  selection; K's stateless preview is not an input engine.
- Alternatives: a second diff text engine or selection controller (duplicates
  editing behaviour), a vendor fork (duplicates the pinned source), or a
  drawing-only optional provider in the existing vendored editor.
- Choice/why: one optional drawing provider on the existing shared highlight
  resolver, with a default None accessor and a transparent style wrapper. The
  InputEditorStyle public field set stays unchanged for gpui-component's complete
  literal. The provider has a typed buffer-row index, measured widest-label
  sample and per-row number/ink/background. Prepaint captures each visible row once for all paint passes.
  None retains the old number and painting branches. Editing, selection, copy,
  folding, display map, syntax engine and ordinary inputs are unchanged.
- Cost: a seventh patch to carry at the GPUI pin; optional visible-row metadata
  and an O(1) immutable Send+Sync provider. The kit wraps a fresh base style once
  per render; intentionally nested wrappers use the outer mapping, and None
  clears it while preserving all delegated syntax lookups. Unified uses one mapped
  gutter; split has independently mapped source columns. Paseo also paints a
  full-width split header and filters copy through its source-cell model; those
  two behaviors are NOT supplied by this unmounted native split profile.
  Native labels are measured with the real selected font rather than the web
  approximate digit-width formula. The initial kit profile retains the existing
  six-point gap; final reference geometry/consumer captures remain unverified.
- Changed: src/input/editor/highlighting.rs, src/input/base/element.rs and its
  src/input/base/state.rs and src/input/mod.rs. File notices and every
  changed block are marked Vessel patch. No other vendored crate is changed.
- Checked: external drawing/resolver and viewport-coordinate source prechecks
  passed. Exact08b1 Kit compilation executed16 tests (13 passed,3 failed);
  corrected0813 fixtures have separate pending executions, not a profile PASS.
  The native workspace
  cannot execute a dependency's private dev-tests. At the lead's ruling, new
  private fixtures were removed and behavior moved to public-API kit windows:
  `code_editor::diff::mapping_tests` (complete-literal/nested-clear/syntax,
  None gutter/sample/tint/selection/clipboard), its `viewport` child (actual
  owner scroll including cached child, bounded provider calls, offclip/empty
  direct IME queries, boundary rows and unchanged None coordinates), and
  `code_editor::diff::document::tests` (owner keyboard reveal and real wheel
  packets). The first actual run passed resolver/gutter/tint/cached-parent/None
  cases and failed empty-mask projection plus two recursive-list-borrow fixtures.
  The corrected actual-owner fixtures remain unverified until their own run.
  Mapped label right-alignment, private folded layout-array ordering, visible
  selection-path z-order and touch-handle paint remain source/consumer-capture
  obligations: the public scene API exposes quads, not selection paths/handles.
  The kit profile disables folding. No inaccessible private value is asserted
  as runtime evidence.

- Document viewport hunk (same change7): mapped **readonly** editors intersect
  their full bounds with the parent mask when choosing shape/paint rows only.
  Empty masks project zero source rows. When its width cache is empty, the
  existing engine measures one longest-line candidate once for horizontal scroll
  metrics, then caches it; ordinary None paths and gutter/space samples remain
  unchanged. Full layout height, display map and scroll metrics are retained. This permits one outer scrolling document instead
  of nested fixed-height cards. The ordinary None branch and token-measure
  projection keep their old viewport. No notify is issued during paint.
- Known extent cost: the cold longest-line measurement scales with that line's
  length (for example a minified file). A stable width-cache key reuses it; no
  per-frame repeat is claimed or accepted. Its key includes document revision,
  font/size, wrapping and tabs. This is a documented lead-approved distinction,
  not a measured performance pass or a total shape-call assertion.
- Position lookup: only mapped readonly buffers require a requested buffer row
  to be in the shaped cache. Both line_and_position_for_offset and the separate
  TextInputHandler::bounds_for_range endpoint loop refuse unshaped positions;
  the latter never paints a selection. Selection paint clips its own complete
  range to visible shapes; touch handles use the independent position helper,
  hiding only an unseen endpoint. Clipboard still reads complete engine text.
- Known upstream defect intentionally retained: ordinary unmapped inputs in
  base/state.rs line_and_position_for_offset and bounds_for_range can saturate
  a preceding offscreen offset to the first visible line's local zero. Fixing
  ordinary editor behaviour is separate; patch7 changes mapped readonly only.
- Checked source status: external element2921f9ae + statee5e657f5 received lead
  and V1 precheck. The first fixed-lock Base test command stopped before tests:
  Cargo refuses dev-tests for a dependency outside workspace membership.
  No standalone lock or temporary workspace member is added. The public kit
  fixtures above replace the removed private test source. The13/3 historical
  result and corrected-source pending state are recorded above; no source
  precheck or partial test result is consumer, UI or OS approval.

- Wheel routing (same change7): actual0813 public tests executed15/1/0;
  keyboard reveal/empty mask/cached2500 passed, but the native wheel fixture
  kept its outer list at0. Source-prechecked successor suppresses incidental x
  drift ONLY for mapped+readonly+no vertical overflow+vertical-dominant packets.
  Horizontal-dominant, ordinaryNone and vertically overflowing inputs retain
  their existing route; hover/menu cleanup still runs. This retains one native
  engine/owner scroll, not a relay or another scroll controller. Tests keep the
  original zero/drift assertions and add horizontal/ordinary/overflow cases.
  The failed loop did not identify its iteration, so x-drift attribution and
  the successor's runtime result are still unverified.

- Exact successor evidence:4133964f6 Kit strict all-target Clippy0 and public
  diff fixtures19/0/0, with changed Base/Kit compilation and no skipped steps.
  The same original wheel assertion now passes with zero/-0.5 vertical drift;
  horizontal-dominant inner scrolling and ordinaryNone/mapped vertical-overflow
  routing pass too. Exact pre-fix25951 diagnostic identifies Scroll,x=-0.5,
  inner(-0.5,0) and unchanged outer(0,0), not a guessed cause. The ordinary Kit
  syntax test outside the diff filter separately passed1/0/0 on exact413 with
  Base/gpui-component/Kit compilation (selection163829); neither result is every
  ordinary editor test or the full Kit gate. No vendor private
  test, real Linux/OS input or consumer capture pass is claimed.

- Capture handoff (not yet built/run): kit example `mapped_diff_audit` is a
  supplementary control surface using the production DiffDocumentEditor and
  one VirtualList. It has2500 fixed source rows, an unnumbered hunk header,
  removed English, added Korean, a7-digit mapped number beside short numbers
  and a long wrapped line. It creates no node/session/repository. After the
  change is on the line, the lead's Linux/Xvfb audit can inspect these steps:
  1. Open at1280x844 then390x844 (`VESSEL_APP_SIZE=390x844` selects the latter),
     dark and light (`VESSEL_APP_THEME=light`). Row3 number9999999 and nearby
     short numbers should share the gutter's right edge; ordinary source
     editor gutters must be captured separately for the unchanged None path.
  2. Choose Wrap; drag from removed row2 through added Korean row3 into the
     wrapped row4. Inspect visible selection above the row tints. Copy with
     the platform shortcut and compare with the exact selected source text,
     without presentation numbers. Select beyond an offclip boundary and
     repeat after scrolling; inspect any visible touch handle on a supported
     touch platform (Linux mouse capture does not prove that platform path).
  3. Choose Scroll; move horizontally on row4, then vertically into the2500
     row document and use End/Shift-Up while focused. Inspect fixed gutter,
     owner scrolling and selection. This is control evidence only; actual
     fake-fleet C3 first-use still needs the mounted feature surface.
  Private folded-array order remains source-only; the profile disables folding.
  No capture exists yet, and this example is not a substitute for an exact
  changed-source gate. Builds must use the prescribed remote VM path.

### 9. Read the existing document revision before owner projection

- Purpose: distinguish an unchanged old display from accepted A-to-X-to-A
  edits while an owner's model-to-editor projection is pending. Equal text
  cannot prove that no input occurred before a queued owner notification.
- Choice: one readonly `InputBaseState::document_revision()` accessor over
  the existing counter. No counter, setter, reset, subscription, event, undo
  or editing-engine behavior is added. A regression edits the real EditorState
  from A to X to A and retains a changed revision despite identical final text.
- Why: the engine already advances its revision synchronously with edits;
  another owner event listener would have the same queued-delivery limitation.
- Costs: one accessor to preserve at the pin. The counter wraps and is only
  comparable within the same live state; it is neither a file revision nor
  durable identity, a terminal remote-effect fence, or write authority.
- Changed: `src/input/base/state.rs`, accessor and regression only.
- Checked: bounded source review and requested Kit checks passed. Exact
  1d79bf2e ran locked all-target Kit Clippy with warnings denied (run
  wp-files-narrow-20261115T190015Z-1d79bf2e, fonts and cargo rc0). The same
  four source blobs on announced base13, exact936d1afd, executed the real
  CodeEditor A-to-X-to-A case:1 passed/0 failed/0 ignored,243 filtered
  (run wp-files-narrow-20261116T002923Z-936d1afd, fonts and cargo rc0,
  fresh gpui-base and Kit code generation). V1 independently checked both
  receipts and whole-file equality. This is not a whole app, OS-input or
  C5 queued-input/lifecycle consumer approval.
- The vendor-private regression remains **UNEXECUTED**: the supported build
  interface has no separate private-test recipe with its absent development
  lock. No alternate manifest, dependency or lock was invented. The Kit case
  exercises the same production engine but is not execution of that private
  vendor case. Revision comparisons still require the same actual editor
  instance; equal wrapping values are not cross-editor or disk authority.

## `gpui-pre` 0.3.10

Upstream: the `gpui-pre` snapshot of Zed's `gpui` (zed@08cbb88),
Apache-2.0 (`LICENSE-APACHE` beside it). The `.crate` it was taken from
had SHA-256
`df4b5f8d0c278308df2f11e0bfe0212dd77d7848ce1bdc4b9d513334414396f6`
(the checksum `spikes/native/Cargo.lock` held before the patch).
Removed from the copy: its `Cargo.lock` (unused for a dependency). Only
the app's workspace (`spikes/native`) uses it; the release workspace's
small programs keep the published crate.

Changed: `src/elements/div.rs` (change 5), `src/window.rs` and
`src/platform.rs` (change 8), `src/text_system/line_wrapper.rs` (change
10), `src/platform/test/window.rs` and `src/app/test_context.rs` (change
11), each marked `MODIFIED by Vessel` at the top and `Vessel patch` at
each change.

### 5. A drag starts at the distance an element names

- Purpose: a press on a row that can be dragged stays a press until the
  pointer has clearly moved. Paseo's web draggable list waits 6 points
  before it picks a row up; GPUI starts every drag after 2, so a
  slightly shaky click on a sidebar row (S2's reordering) dragged it.
- Upstream's constraint: the distance is one private constant,
  `DRAG_THRESHOLD`, read by every element's mouse-move listener in
  `Interactivity::paint_mouse_listeners`; no element can change it.
- Alternatives:
  1. The row tracks its own press and move instead of `on_drag`. A
     second drag model beside GPUI's, with its own drag view and drop
     targets, in each list that wants Paseo's distance.
  2. Changing the constant to 6. Every existing drag (the queue's rows,
     the components library's) would change at once.
  3. **This change**: `Interactivity::drag_threshold` and the fluent
     `StatefulInteractiveElement::drag_threshold` store a distance on
     the element; the mouse-move listener compares with it, or with
     `DRAG_THRESHOLD` when the element names none.
- Why 3: one field, two builders and one comparison; every caller that
  names nothing behaves exactly as upstream. The kit names Paseo's
  distance once (`spikes/native/kit/src/drag.rs`, `LIST_DRAG_DISTANCE`).
- Cost: the GPUI core is now a copy to carry at every GPUI pin (re-copy
  the new version, re-apply the diff of `div.rs`), 8 MB of source in the
  repository, and every build target compiles GPUI from this path once.
- Checked: the kit's tests `drag::tests::a_list_row_waits_for_paseos_six_points`
  (5 points: no drag; 7: a drag) and
  `drag::tests::an_element_naming_no_distance_keeps_gpuis_two` (1.5: no
  drag; 3: a drag), through real mouse events in a test window.

The patch7 kit consumer also names Paseo's terminal-blue diff selection and
muted context-number ink separately from the unchanged ordinary source profile.
Its real-window readonly/select/reflow fixture is added but not yet executed.

### 8. A user zoom per window

- Purpose: the app zooms its whole content as Paseo's desktop app does
  (Ctrl+= / Ctrl+- / Ctrl+0): everything larger and still sharp, less of
  it in the window, and a click landing on what is drawn under it.
- Upstream's constraint: a window's scale is the platform's (the
  display's DPI), read in `Window::bounds_changed`; the one call that
  changes it, `Window::set_scale_factor`, exists for tests only. `rem_size`
  scales only what is sized in rems, and the kit sizes in points.
- Alternatives:
  1. Multiply every size in the kit and the app by a factor. Every token,
     literal size and size test would carry it, and GPUI's own elements
     (scroll bars, the input base) would not follow.
  2. Size everything in rems. A rewrite, with the same gap in GPUI's own
     elements.
  3. **This change**: `Window::set_zoom` and `Window::zoom` keep a
     multiplier on top of the platform's scale. `scale_factor` is the
     platform's times it and `viewport_size` the content size divided by
     it, so layout, paint and hit-testing run in the zoomed space. Events
     from the platform (the window's input callback) arrive with their
     positions and pixel scroll distances divided by it; GPUI's own
     synthesized events are in that space already and are left alone.
     Positions the platform needs leave multiplied by it: the IME's caret
     and selection rectangles and its point lookups
     (`PlatformInputHandler`), the window menu's position, the client
     decorations' inset and the macOS traffic lights. The visual viewport
     and the platform's insets come in divided by it.
- Why 3: one field and one conversion at each crossing between GPUI and
  the platform; text and images rasterize at the zoomed scale, so they
  stay sharp, and nothing in the kit or the app changes its sizes. At zoom
  1 every conversion is skipped or exact, so a window nobody zooms
  behaves as upstream.
- Kept in the platform's space: what is about the window on the screen
  (`bounds`, `window_bounds`, `resize`), so saved window sizes do not
  change with the zoom. `set_zoom` keeps the zoom between
  `Window::MIN_ZOOM` (0.25) and `Window::MAX_ZOOM` (5) and ignores a value
  that is not a finite number; it runs the bounds observers, as a resize
  does.
- Cost: `window.rs` and `platform.rs` join `div.rs` in the diff to
  re-apply at each GPUI pin; a new crossing between GPUI and the platform
  in a later version needs the same conversion.
- Checked: the kit's tests in `spikes/native/kit/src/zoom/tests.rs`,
  through the test window's platform callbacks: at zoom 1.25 a window of
  1000 by 800 points lays out in 800 by 640 and paints at scale 2.5 on a
  display of scale 2, its size on the screen unchanged; a platform resize
  keeps the zoom; a press at 150 platform points lands on a 100-point
  target at zoom 2 and misses it unzoomed; the zoom stays within its
  bounds and ignores a non-number. The IME's rectangles and the window
  menu reach the platform only in a real session and are not checked yet:
  an IME's candidate window and the window menu at a zoom other than 1 are
  still to be looked at in the app on Linux.

### 10. A wrapped line never starts with `?`

- Purpose: an English confirmation title ("Remove this device?") wrapped
  with its `?` alone on the next line (TRACKER 772, the G4 Devices
  captures). Text wrapping must never break before `?` (UAX #14 class EX,
  rule LB13).
- Upstream's constraint: `LineWrapper::wrap_line` places a break
  opportunity before every character `is_word_char` leaves out, CJK
  included. `!`, `)`, `]` and the closing quotes are word characters, so
  they stay on their word. `?` and `/` are left out on purpose, so a long
  path or a URL's query (`foo?b=2`) can wrap.
- Alternatives:
  1. Make `?` a word character. Then `foo?b=2` could no longer wrap at
     all, which is the case upstream kept `?` out for.
  2. Put a no-break joiner before `?` in every title. Every caller would
     carry it, and copied text would keep the joiner.
  3. **This change**: `wrap_line` places no break before a `?` and one
     after it, before the next word character, as it does after a space.
     `is_word_char` is unchanged.
- Why 3: one rule in the one wrapper every text element uses. The word
  before a `?` moves down with it, and a query in a URL still wraps after
  its `?`.
- Cost: `line_wrapper.rs` joins the diff to re-apply at each GPUI pin. A
  single word longer than the line still breaks wherever it must, `?`
  included.
- Checked: `spikes/native/kit/src/dialog/title_wrap_tests.rs`, through the
  test text system's wrapper (8 points a character). "Remove this
  device?" at 148 points starts its second line at "device?", not at the
  `?`, and "aaaaaa?bbbbbb" at 84 points wraps after its `?`. Not checked
  yet: a title in the app's own dialog with the real fonts.

### 11. Explicit real accessibility activation in test windows

- Purpose: a secure field must be observed as an actual PasswordInput node with
  no value. A configuration constant is not evidence that the frame emitted it.
- Upstream's constraint: TestWindow inherits a no-op a11y_init; the real window's
  activation callback is discarded, so its accessibility flag/tree never activates.
- Alternatives: fabricated test nodes, a second accessibility renderer, or only
  checking policy data. These cannot prove the existing frame's real output.
- Why: retain the real A11yCallbacks and invoke activation explicitly outside the
  test-window lock through TestAppContext::simulate_accessibility_activation.
  The existing callback/flag/frame/debug_a11y_tree_json path does all real work.
  A false return means no accessible adapter was installed and is never a pass.
- Cost: two test-support files to carry at each GPUI pin; unactivated tests keep
  their original behavior. No production backend, renderer or default activation
  changes. Kit's typed SDK-snapshot test decoder adds only direct dev edges to
  the existing workspace serde/serde_json versions, no production dependency or
  package/version change. No raw snapshot is printed.
- Checked: exact87aadffd locked Kit all-target Clippy0 and full Kit lib244/0/0
  in schedules-20261116T013649Z-87aadffd and014515Z-87aadffd, all fonts/cargo
  steps0/no skip with actual changed Kit Checking/Compiling. The new actual
  ordinary-editor case executed: inactive/no tree before activation, then real
  TextInput role/label/reference value and no PasswordInput node after a frame.
  All30 run-file hashes and four step digest prefixes were verified. Local
  rustfmt/source-size/token/diff0. Vendor's own test suite: not executed. V1
  adoption still owed; no OS accessibility bridge, secure-field producer,
  native pixels or consumer approval is claimed.
