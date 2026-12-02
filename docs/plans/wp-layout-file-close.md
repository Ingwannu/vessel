# File close ownership in the sole layout dispatcher

Status: the conservative precommit guard passed bounded source/affected narrow
checks. The real File owner and opener remain staged; there is no completed File
close-dispatch or payload-retirement approval here.

## Files Explorer Back

The Files Explorer's desktop Source editor uses the existing `CodePanel`
viewer as its owner. Back reads the current GPUI buffer synchronously. Cancel
keeps that editor, its undo history and its draft. Discard releases only the
opening and buffer revision named by the current prompt. A subsequent open of
the same path gets a fresh identity. Re-selecting the path while the owner is
still open reuses it. Back waits for an outstanding read or write, and keeps a
buffer whose write lost its receipt. It never starts a write.

- Purpose and intent. Preserve accepted text before leaving Files, including
  a draft the editor's deferred change callback has yet to report.
- Existing assets and constraints. The viewer already owns `CodeEditor`, the
  guarded `EditorModel`, and the registered project or worktree. Scoped desktop
  openings carry the original machine, node and connection epoch with the
  root. The path remains on that viewer. The legacy file reply carries a path,
  so the viewer drains pending reads and a write before releasing ownership.
- Alternatives and choice. Moving the whole staged multi-pane owner would
  also require its Explorer mount and dispatcher integration. The live Back
  action uses the existing Kit dialog and editor revision with a monotonic
  opening and prompt ID. This makes old prompts, edit events and autosaves
  ineligible for a later opening with the same path.
- Impact. Cancel resumes eligible autosave on the same buffer. A clean return
  to the tree is immediate once reads and writes have settled. Confirmed
  discard is local. Copy draft remains available on a deleted source while the
  opening is retained. The same read settlement still updates the missing-file
  watch and starts the image byte fetch for the preview. Multi-document
  retention, retirement recovery, actor-level correlation of legacy file I/O
  and layout-driven tab closes are separate
  dependencies.

Fixture regression from `spikes/native` uses
`cargo test --locked -p vessel-app --bin vessel-app files_back_`. The framed
fixtures cover Cancel, Discard, changes after the prompt, pending reads, and a
save that lost its reply. The deletion draft-copy and image-decode tests cover
the receiving behaviors beside Back.

## Shared layout guard

The prepared implementation now rejects a generic metadata transaction before
commit when any original File tab is removed or retargeted, including automatic
compact truncation and remove-then-reopen with a fresh tab. Ordinary moves,
Modified updates and non-destructive opens remain available. Generic File close
also refuses before local completion until the concrete owner joins. This is
conservative refusal, not the completed owner dialog integration. Keyed completion
remains a separate trusted owner entry with its original key/plan checks.

## Decision Log

- Purpose and intent: let the File owner inspect its actual editor, pending read
  or write and unknown outcome before removing a File presentation. A cached
  `Modified::Clean` flag alone is not enough to dispose of an owned buffer.
- Existing assets and constraints: immutable ClosePlan captures the original
  target and tab; keyed completion rechecks both. The workspace File owner has
  the retained buffer, original root receipt, write tickets and shared dialog.
  The existing layout dispatcher owns keyboard, menu and sheet placement.
- Alternatives: duplicate File confirmation in layout; infer a buffer from the
  active session; trust cached Clean; or call the concrete owner before removal.
- Choice: the same dispatcher calls `request_layout_file_close(original_key,
  original_plan, window, cx)` before generic effect/modified handling, including
  Clean plans. `FileCloseRequest::NotOwned` permits generic handling only for a
  non-File target; `Handled` includes refusal, cancellation and pending dialog.
- Why: only the buffer owner can mirror accepted engine text and distinguish
  a safe local discard from an original pending or unknown remote effect.
- Benefits, costs and effects: no second dialog, close manager or registry.
  The async owner must retain the original key/plan and use keyed completion
  after a safe disposition. A successor target cannot be closed by an old reply.

## Required write-path inventory

- Keyboard and menu current/before/after/others/pane plans route each File plan
  through the owner before generic Clean/local checks. A handled refusal stays
  handled so the desktop CloseWindow fallback cannot discard the window.
- Both compact sheet close controls and backdrop dismissal use the same owner
  dispatch. They cannot call the pure `dismiss_sheet` directly for a File.
- Revealing an earlier compact sheet can remove later sheets inside the model.
  Before committing an open/reveal, compare the planned metadata with the
  original layout. Any implicit File removal needs the owner protocol, or the
  transition refuses without publishing that metadata. Postcommit notification
  cannot grant discard permission retroactively.
- Generic passive retarget is not an owner-confirmed File close. Until a concrete
  preview replacement protocol exists, replacing/removing an existing File via
  that route must refuse. Opening a distinct file may allocate its actual tab.
- Canonical preference replacement and acknowledged locator loss are external
  retirement/recovery events. They must preserve dirty/unknown owned payloads
  and invalidate UI admission; they never grant discard or remote cancellation.
- Keyed `layout_close_settled` is completion, not a user-facing request. Its
  trusted File caller uses it only after owner approval and releases the tab's
  buffer binding only after actual removal. Other tabs may share the buffer.

An automatic-removal preflight must not create a second book or persistent ticket
issuer. It may compare temporary metadata trees before the existing atomic commit.
An asynchronous dialog cannot be awaited inside the layout borrow. Conservative
refusal keeps the current tree and input while a supported explicit close settles.

## Required consumer evidence

The product consumer removes only the owner entry's required literal test gates
and installs its real caller in the same union. It must prove cached Clean with
new accepted text, dirty Discard/Cancel, pending/unknown reads and writes, stale
target completion, shared-buffer bindings and compact automatic removals. No
sent mutating attempt may be aborted, replayed or treated as resolved by a new
read, reconnect, discarded local text or a retirement notice. These durable
unknown-outcome holds apply to possibly mutating writes and path mutations.
Readonly acquisition blocks close while its original ticket is pending, but its
own definitive read reply, refusal or bounded deadline may settle that read;
ordinary bounded read cleanup does not create an indefinite unknown-write hold.
The caller retains the original connection, root receipt and owner correlation.

The raw ClosePlan target getter and current-target query are presentation
snapshots. Neither proves an incarnation, UI visit, transport lease or close
authority. Actual owner tests and the combined source/gate remain required.

## Bounded split receipt

Strict Kit/App all-target Clippy passed in run
`wp-layout-core-union-20261115T164427Z-36c8de04`. Runtime
`wp-layout-core-union-20261115T170907Z-36c8de04` is **red overall**:
Kit206/0/0 plus App108/1/2 ignored. The one failed Explorer fixture is excluded
from adoption. All three File guard GPUI cases and all eleven generic hook cases
passed explicitly. File guard files equal selected 3a755fac + 178deeff source;
the shared module is composed, with the exact transaction function/registration
equivalent rather than an identical whole module or isolated executed tree.

This permits the bounded conservative guard source, not actual C5 payload,
dialog, buffer release or close authority. The newer lead/consumer union still
owes its own gate and real owner evidence. Explorer and the whole assembly are
not approved by these affected-case results.
