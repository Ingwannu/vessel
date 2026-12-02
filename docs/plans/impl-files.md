# File panels callers (ADR 0105)

Status: A1 (live watch of the shown file), A2 (Explorer Duplicate) and A3
(Explorer Download) implemented on package base 14.9. The node packet
assigns ADR 0083's five methods protocol 27 (assigned at its node-line
merge, node head d077aa94); until that number reaches this line every caller
here keeps its earlier behaviour (`view::workspace::file_panels::offered` is
false while `FILE_PANELS_PROTOCOL` is None or the machine is older). The page's
watch of the shown file is a node-line packet (`web/` stays equal to a
node head here): `docs/plans/impl-files-page.md` on the node line.

## Paseo reference (0.15.4)

- `app/src/file-panels/file/handle.ts:147-176`: a file is observed while its
  tab is on screen; coming back reports what changed meanwhile.
- `handle.ts:228-259`: a version the handle already has (its own write
  included) is no change; a missing file is confirmed by a read before it is
  reported deleted; nothing is reported while the handle writes.
- `file-panels/file/daemon-session.ts:23-56`: `fs.file.subscribe` gives the
  initial version, then `fs.file.update` pushes each new one.
- `file-panels/source/editor/model.ts`: a clean buffer follows the disk, a
  modified one enters the conflict (already ported as `view::workspace::editor`).

## A1: what is built

- `view::workspace::watch`: the decision. One observation out at a time,
  anchored on the last answer (`after`); a Ready revision whose hash is the
  content shown (the editor's version, else the last read-only read) is no
  change; on the first answer a revision other than the shown content, or
  Missing, is a change; after that any state other than the anchor is a
  change. Nothing is asked before a read of the file has landed, so the
  first answer is judged against what is shown. After each answer the rest
  of `pace::QUIET` (1 s) is waited out. The node's `unavailable` (its 64
  observers busy) is asked again after the pause from the same anchor; any
  other failure stops the watch until the file is opened again. The link
  has no cancel: an observation of a file left is ignored and holds a node
  observer and a wait share until the node's 30 s heartbeat.
- `app::areas::workspace::code::watch`: asks while the panel is out on Files
  and the machine speaks the file panels protocol (after the shown file's
  read answers, when the panel opens, when the tab turns to Files, after
  each pause); a change runs `reread_shown_file`, the same re-read a git
  write runs (extracted from `reread_files` with no change in behaviour).
- `link::workspace`: `FileAsk::Observe` and `Answer::Observed` over the
  client SDK's `observe_workspace_file` (its 70 s deadline maps to
  `Problem::Gone`).

## A2: Explorer Duplicate

- Paseo: `components/file-actions-menu.tsx:214-222` puts Duplicate in the
  manage group after Rename, only when `fsEntryDuplicateEnabled`;
  `hooks/use-file-explorer-actions.ts:267-282` lists the parent again after
  a success; `components/file-explorer-pane.tsx:786-803` selects the copy or
  shows `duplicateFailed`.
- Built: `Action::Duplicate` in group 3 after Rename, in the menu only when
  the root's machine has the file panels' calls; `FileAsk::Duplicate` over
  the SDK's `duplicate_workspace_entry`; on success the copy's folder is
  listed again; a refusal shows the machine's reason under the existing
  "The machine did not make this change" note, as rename and delete do.
  Words: Duplicate / 복제 (Paseo's `fileActions.duplicate`).
- Difference: this tree has no selected row, so the copy is not selected.

## A3: Explorer Download

- Paseo: `components/file-actions-menu.tsx:187-196` puts Download in the
  reference group (after Copy relative path and Reveal, before Add to
  chat) for an existing file; `stores/download-store.ts:356-376` hands the
  bytes to the browser's download (Electron asks where to save);
  `components/download-toast.tsx:20-21` says `downloadComplete`, or the
  call's message, else `downloadFailed`.
- Built: `Action::Download` for a file, in the menu only when the root's
  machine has the file panels' calls; the platform save dialog starts in
  the Downloads folder with the file's name; `FileAsk::Download` runs the
  client SDK's `fetch_workspace_file` (pages of `file.read_bytes`, each
  checked against the first page's version) into
  `link::workspace::download::Output`: a hidden partial file in the chosen
  folder, hashed while written, renamed over the chosen path only when its
  SHA-256 is the version's, removed otherwise (an error, a changed file, a
  dropped transfer). A toast says Download complete / 다운로드 완료, the
  machine's reason, a changed file, or Download failed / 다운로드 실패 with
  the system's reason (also when the platform cannot show its save dialog,
  as under a bare X server with no desktop portal).
- Dependency: `sha2 0.11` for the link, already in the native lock through
  the client's crates (no new package; the root workspace's version). About
  lists it (MIT OR Apache-2.0) with the role "Checking downloaded files" /
  "다운로드한 파일 확인".
- While pages arrive, the held toast shows the bytes written to the partial
  file and the byte total from the first validated revision. Before that
  revision the toast shows the file name and a downloading state. The final
  success toast follows the hash check and atomic rename. A partial file needs
  room beside the chosen one.

### Download progress ownership

The Files menu captures the original connection, project or worktree root,
and relative file path before displaying the save picker. The link admits that
exact connection and reuses the client SDK's checked paging loop. Counting at
the sink captures successful writes to the temporary file. Counting replies
would include bytes the destination could not accept.

Each download owns a latest-value channel. It can coalesce updates while the
UI is busy, and the newest download owns the global progress toast. Older
downloads can finish their own copies without replacing that toast. Dropping
the receiver or retiring the original connection cancels pending reads. The
sink also checks its original admission and receiver immediately before
publishing, so a transfer refused before publication leaves an existing
destination intact. File identity and hash validation still come from the
existing SDK and sink.

Run `cargo test --locked -p vessel-app-link --lib workspace_download_progress_`
and `cargo test --locked -p vessel-app-view --lib workspace_download_progress_`
from `spikes/native`. Fixtures use a framed peer, disposable output and the
existing toast model.

## Explorer Collapse Folder

Paseo 0.15.4's `file-explorer-pane.tsx` distinguishes the context menu's
Collapse Folder from clicking a folder row. The menu removes the folder and
its descendants from the expanded paths. A row click folds just that folder
so reopening restores the branch's earlier shape.

Vessel uses the existing Files expansion set and `RelPath::starts_with`,
which compares whole components. Clearing the menu target's subtree keeps
similarly named siblings open and leaves cached directory listings available
when the folder is reopened. The operation is local and idempotent. The
focused GPUI fixture is `files_collapse_folder_menu_closes_its_subtree`.

## Workspace text read classification

Pinned Paseo 0.18.1 classifies before advertising its stream kind. It
checks the known binary and image extensions, UTF-8 across chunks, NUL
anywhere, and a control-byte share above 30%. `file.read` follows that
decision and captures the requested page during the same SHA-256 pass.
That binds the page, content kind, and revision together on the opened
regular file. A short read or a metadata change during that pass refuses
the result. The existing resolved root, `.git` and regular-file checks
still admit the file before the scan.

The page is at most 1 MiB. Scratch storage is a 64 KiB block and up to
three UTF-8 continuation bytes beyond the captured page. The scan uses
the existing 64 MiB file-operation ceiling, which includes Paseo's
50 MiB web Source budget and 10 MiB native Source budget. Oversized reads
are refused by the existing file error path. The separate 8 MiB limit
still applies to rehashing the source of a guarded write. Page reads
share the existing four-worker budget. Disconnects, RPC cancellation and
timeouts signal the scan, which stops at a block boundary and retains its
worker slot until the blocking operation exits. Each page performs a fresh
scan so the reader never trusts classification based on an earlier
size/time alone. This costs one bounded sequential read per page. No
protocol shape or number changes. Git blob and binary transfer keep their
own limits.

The opened file's SHA-256 is now comparable to `file.observe` even above
8 MiB. A mounted browser pane restarts observation with a fresh snapshot
after a reconnect. Failure to set up a platform watcher or an error from
the watcher falls back to five-second polling within the request's
heartbeat. Disk and scope refusals still propagate. A dropped connection
or cancelled RPC stops waiting and releases its watcher. Hiding a browser
file pane sends `cancel_observation` with the exact pending call ID. The
tab bridge holds abort handles only for calls decoded as `file.observe`.
Cancellation drops the node future and its existing RPC cancellation
handles the watcher. Revealing the pane takes a fresh snapshot against the
same retained file state. Calls on another socket and file writes have no
entry in this cancellation path.

The GPUI Files viewer retains its document and editor when the fleet
reports a new admission for the original authenticated node. Its first
observation checks the original session still resolves to the same
checkout, then reads a fresh snapshot on the selected lease. An
observation or read from a retired epoch cannot update this opening.
The editor reconciles the new disk version with the live text control and
shows the existing conflict for a dirty draft. Observation grants read
authority only. The retained editor's save guard remains with the original
opening and no uncertain write is replayed.

## Explorer folder rename

Files keeps the renamed branch expanded after the node confirms the existing
`file.rename` request. Move its expanded paths by component prefix and fetch
fresh listings for the new paths. This retains nested expansion and leaves
similarly named siblings alone. Old listings and their sort metadata describe
a different disk path, so they are cleared instead of moved.

A successful `file.rename` removes the cached index for its resolved
workspace before the reply. The next Files name search rebuilds that
index. Removing the whole slot lets an already running refresh finish
without publishing back into the new slot. Other workspace caches keep
their entries, and refused renames keep the source workspace's cache.

The Git-backed index excludes unstaged deletions because a filesystem
rename leaves a tracked old name in Git's index. Its separately bounded
deletion listing also covers old names when the main listing reaches its
output limit. The node test
`workspace::tests::file_names::confirmed_rename_updates_only_its_workspace_name_index`
uses two disposable Git workspaces to cover refusal, success and cache
isolation.

A successful create-only write (`WriteExpect::Absent`) uses the same
invalidation. The next search finds the new path under the usual ignore
rules. A refusal or a content-guarded save leaves the warm index in place.
Creating an empty folder also keeps the index because name search returns
file paths. The node regression warms an empty checkout before creating
both entries, verifies the new file on the next query, and checks that
refused creation and a sibling workspace retain their cache slots.

The existing file action keeps one rename pending with its original machine,
request and registered root receipt when available. A reply can update the
tree only for that origin. Refused renames keep the original expansion and
show the existing node error. The framed regression is
`cargo test --locked -p vessel-app --bin vessel-app files_rename_keeps_the_expanded_branch_and_relists_its_new_paths`
from `spikes/native`.

## Files root listing Retry

Paseo's Files error offers Retry for the root listing. Native now offers the
same action on a failed root row. It reuses the read-only `file.list` request
and the usual listing and sort projection. The retry's pending state is
local to Files and replaces the error with loading while the request runs.

The action captures the admitted checkout and the root acquisition when its
button is rendered. The existing scoped code-source dispatcher reads that
root and returns the retry ticket. The original pane consumes only its exact
reply. This keeps an obsolete button, a stale connection, or an ordinary
refresh from settling an unrelated retry. Failure restores the error row so
the user can retry again.

## Open the active file in an external editor

The native workspace header opens the active Files document at its last
requested line. This matches pinned Paseo's header planner, which passes the
active file tab's `lineStart` to the local editor target. Keep the requested
line on the opening because the in-app reveal is consumed as soon as the
viewport reaches it. A later explicit line for the same file updates the
launch location without replacing the editor buffer.

The header uses the current local admission and the exact document
opening, including a same-path reopen. The editor chooser and both
launch buttons act on the context that drew them. Leaving the Files
presentation dismisses its chooser. Enter and Space activate the focused
header button; the chooser uses the kit's navigation and restores focus
after a choice. The preferred target remains specific to the host and
project. Reads of launch metadata leave the draft and save state alone.

The Explorer menu captures the selected workspace root acquisition. The
sidebar's folder action captures the original local connection and card
path. Both discard an older selection after a workspace or host change
so an old relative row never resolves against a new checkout. The
existing launcher still checks canonical paths and reports refusal with
the action's error words.

The native suite's `files_header_launches_the_retained_line_by_pointer_and_keyboard`
drives the rendered header through the recording launcher.

The assistant reply's Markdown can also hand an explicitly activated
outside-workspace directory to the local file manager. Pinned Paseo's
path opener distinguishes these folder targets by a trailing separator,
including `file:///…/` and `~/…/`. The native renderer keeps authored
href escapes separate from literal prose and inline code. A local host is
established by the selected session's authenticated binding and the
desktop's node identity. The message revision, conversation opening,
layout and connection must still match after resolving the path.

This is a desktop handoff. Checking only metadata for the explicit
directory and checkout root keeps arbitrary assistant paths out of file
reads, listings and editor arguments. An inside-workspace spelling
cannot escape that rule through a symlink. The local launcher receives a
canonical directory. A missing directory, a file, no usable local
authority, or the desktop rejecting the request produces Paseo's
outside-workspace toast. The assistant reply's owner is checked again
before reporting a delayed rejection. See ADR 0123 for the native
handoff and the meaning of desktop acceptance.

## Differences from Paseo

- The node's observation is a finite call, not a pushed stream (ADR 0083):
  the loop asks again, at most once a second.
- A missing file is not confirmed by a separate read first: the re-read the
  change triggers is that read (the editor model turns its NotFound into the
  Deleted conflict).
- Paseo observes every file tab on screen; this panel shows one file at a
  time, so there is one observation.
- A remote watch refusal other than `unavailable` stops the current
  watch. In the browser a reconnect resumes with a fresh snapshot.

## Validation

- View unit tests (`watch_tests.rs`): protocol gate, one observation at a
  time and the pause, quiet heartbeat versus change, the editor's own save,
  the first answer against the shown content, deletion once, stale answers,
  nothing asked before a read landed, busy observers asked again from the
  same anchor, every other failure stopping the watch.
- App GPUI test over the framed test link: a changed revision for the
  shown, clean editor sends `file.read` for that file.
- Menu order tests: Download before Add to chat in the reference group,
  Duplicate after Rename in the manage group, both only with the calls.
- Link sink tests: the whole version replaces an old file at the chosen
  path; other bytes or an unfinished download leave nothing; a partial name
  in use takes the next; a hash refusal is an inconsistent download.
- Live observation against a node at the assigned number is owed to the
  captures after the node packet merges.
