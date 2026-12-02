# Session lifecycle in the native app

Status: implementation in progress.

## Reference and existing assets

Paseo 0.15.4: `packages/app/src/screens/sessions-screen.tsx:24-160`
keeps search separate from transcript search, filters hosts and reports partial-host failures.
`packages/app/src/subagents/select.ts:77-104` selects unarchived managed children
across hosts and sorts them oldest first. `subagents/close-tab-policy.ts:5-13`
archives roots on close but removes only layout for children.
`packages/protocol/src/agent-deep-link.ts:28-73` routes an explicit host and session;
credentials, query and fragment are rejected by the desktop link parser.
`packages/app/src/hooks/use-archive-agent.ts` owns archive cache rollback;
`subagents/use-detach-subagent.ts` performs explicit detach.

Existing assets: `view::board::Fleet::tree`, `Card::from_session`,
`link::session::Act`, board and conversation confirms, `Shell::open_session`,
mark/resume/delete calls and title folding are reused. The archive is a board dialog,
not a chronological sessions screen. The sidebar tree caller belongs to its existing
owner. Import/history discovery and transcript search retain their separate owners.

## Decision Log

- Purpose and intent: expose durable sessions, lifecycle operations and parent/child
  navigation consistently without coupling screens to network code.
- Existing constraints: app and node bases are converging; labels and reload are
  staged. A creator is immutable provenance, so detach must not rewrite its history.
- Alternatives: overload archive as history; introduce a second lifecycle command
  dispatcher; filter child identity by mutable title; external UI/data dependency.
- Choice: modify existing lifecycle actions and projections, add isolated `sessions`
  modules for chronological history, navigation and metadata. Reuse existing kit and
  standard collections; introduce no dependency. Workspace archive and restore build on the shared workspace identity contract.
  Managed child detach belongs to its separate subagent package.
- Why: existing confirmation, queue rejection and typed node errors remain the one
  path; pure selection rules can be checked without GPUI or real providers.
- Advantages, costs and effects: small registration seams; independent history UI
  and cross-host addresses; explicit compatibility gates while node features stage.

## Differences from Paseo

- Link scheme and entity names use Vessel node/session identifiers.
- Existing node lifecycle semantics (ADR 0063) govern archive/resume/reload; no app
  request bypasses an unsupported protocol.
- Provider-native subagent tracks require a separate node contract; this package
  concerns managed sessions with a durable creator relationship.

## Structure and data flow

`view/sessions` owns chronological filtering, paging and lifecycle policy.
`link/sessions` resolves node identities and fetches missing sessions with deadlines. A coalesced watch
snapshot retains one destination through reconnect under one deadline; newer
requests abort older metadata reads. An offline alias is refused because it
cannot safely identify a replacement host.
`app/areas/sessions` draws history and metadata using the kit and typed locale API.
The shared session menu delegates lifecycle actions and navigation into this area.
The existing fleet supplies current titles, marks and statuses. No provider process
is started merely to list or inspect history. Existing Tokio test utilities are
enabled only for deterministic virtual-time reconnect/timeout tests; no runtime
dependency is introduced.

### Listing a live session's modes from the CLI

[Decision Log]

- Purpose. `vessel session modes ID` lists the choices the session's
  provider reported, corresponding to Paseo's `agent mode --list`.
- Constraints. Options belong to the active session and its provider.
  A full ID or unique prefix resolves on the selected node.
- Decision. Reuse the authenticated `session.options` read and render the
  selectable `Mode` options in their reported order. Mark the current value
  by its typed ID and show the provider's description when present.
- Alternatives. Harness defaults can differ from the live session, and
  guessing a mode from another option's label can misrepresent its meaning.
- Effects. Listing requires only read access. The node's errors for missing
  and ended sessions carry through to the command.

### Copying a link from Sessions history

[Decision Log]

- Purpose. Copy a shareable link from a listed session while keeping the
  history view, its search and its host filter in place.
- Constraint. A saved alias can reconnect to a different node. The link
  contains the authenticated node ID and the durable session ID.
- Decision. Capture that address from the rendered row and reuse the
  existing ticketed `session.get` lookup and clipboard path.
- Alternatives. Opening the chat first moves the person away from the
  results. Resolving the row's alias at click time can select a replacement
  node. The address lookup may use any authenticated route to the same node.
- Effects. A refused, superseded or mismatched lookup leaves the clipboard
  alone. The action does not subscribe to the session or resume it.

### Renaming a live session from the CLI

[Decision Log]

- Purpose. `vessel session rename ID TITLE` gives a live session a title
  from the command line, corresponding to the name update in Paseo's
  `agent update`.
- Constraints. The selected node owns the session, the title uses the same
  typed limits as the other clients, and a prefix must resolve uniquely.
- Decision. Reuse the existing session selector and the authenticated
  client's `session.rename` call. A full ID goes directly to the node.
- Alternatives. A local metadata edit would bypass the node's title
  event and history. Printing the input could report success before the
  node confirms the session and resulting title.
- Effects. The CLI prints the acknowledged ID and title. The node's
  existing live-session requirement and permission checks apply.

### Inspecting a session from the CLI

[Decision Log]

- Purpose. `vessel session inspect ID` shows the selected session's current
  metadata on the authenticated node, even if the process has ended.
- Constraints. A prefix must identify one session on that node. A successful
  reply must name the exact resolved ID. Terminal arguments and raw failure
  messages can contain private input.
- Decision. Resolve with the existing selector, read `session.get` on the
  same connection, and print a human-readable projection of its typed facts.
  Use the received profile, mode, status and marks with the node and session
  IDs in the output.
- Alternatives. Serializing the whole session exposes launch arguments.
  Reading the log adds unrelated private content and would require a
  separate read budget to represent incomplete history honestly.
- Effects. Inspection works for terminal and structured sessions with the
  existing Read admission. It makes no writes and starts no runtime.

### Setting a live session's advertised mode

[Decision Log]

- Purpose. `vessel session mode ID MODE [--option OPTION_ID]` applies a
  provider-advertised value to one live session. The existing
  `vessel session modes ID` shows the exact option and value IDs.
- Constraint. Provider labels and value IDs can repeat across settings.
  The selected session, option category and provider's current values
  must agree before the CLI reports success.
- Decision. Reuse the existing node connection, session selector,
  `session.options` read and `session.set_option` mutation. Select only
  an advertised Mode value. Require an explicit option ID for ambiguous
  value IDs, and refuse duplicate option IDs on the selected setting.
- Alternatives. A provider default or label cannot identify the right
  setting. A response from a different setting cannot confirm the request.
- Effects. Preflight ambiguity makes no write. A valid selection sends one
  typed mutation using the node's existing Operate requirement. The CLI
  checks the acknowledged option, its category and its current value.
  A refusal or unconfirmed reply exits nonzero without resending.

## Verification

Narrow crate tests/clippy through the shared build slot per commit. One whole native
gate and fake-fleet capture matrix at package end; root gate for the node package.
No live preview, real agent invocation, push or production mutation is authorized.

## Current implementation limits

History searches session title, branch, and the workspace title when the host's
registry follow has it. The shared matcher opts into per-token typo tolerance,
keeps activity chronology and grows the visible window fifty rows at a time.
Project display names still need a projection. Host labels, provider names,
directory paths and transcripts are not surrogate fields.
Paseo performs this search on the host with server cursors. The current node lists
complete rows, so local paging is a compatibility path; bounded host history
querying remains unfinished and is not claimed as cursor parity.
The current host failures are explicit; offline hosts do not contribute invented rows.
Fresh conversation refuses before archiving when a separate new-chat draft already
exists or when a named profile cannot be carried by the current draft contract.
This preserves unsent work and launch identity until the shared tab/profile
contracts provide an exact destination. Archived sessions hide their composer
from the fleet snapshot before the session metadata request has completed.

## Resume point

Done: reference/asset survey; chronological history, host selector and date/page
models; correlated navigation and lifecycle shapes; initial narrow view check
passed 20 tests including six package regressions. Fast size/boundary/token checks
pass. Session identity, link stream forwarding and shell event dispatch were
mechanically extracted to avoid increasing shared file budgets.
In progress: native session confirmations and success-only close/fresh navigation;
framed fake-peer link tests and narrow clippy. The first link clippy exposed helper
test-cfg lint handling and a dispatcher function at its length boundary; repairs
retain the original results and do not weaken the lint configuration.
Ownership: final single-owner table assigns A2 here; subagents/detach, labels
and OS deep-link delivery remain their respective packages. The separate node
worktree stages ownership-fenced workspace archive/recovery behind a typed fake;
its reviewed registry/store dependency is not yet consumer-ready.
Next: narrow checks, current-parent relation and pane close integration, registry
adapter plus pending workspace calls, then package capture/gate evidence.


## History matcher decision

Existing `view::matcher` already implements the reference exact/subsequence tiers
and UTF-16 ranking with UTF-8 marks. Modify it with an additive opt-in constructor
and isolated bounded-edit module instead of copying the matcher or adding a
third-party fuzzy library. Budgets follow `protocol/src/search/text-match.ts`: no
typos through three UTF-16 units, adjacent swaps only at four, one edit through
seven, two above seven. ASCII words and leading slices are the typo candidates;
whole-word highlights identify a typo match. Existing picker defaults and tests
remain the compatibility contract.

## Workspace title search

[Decision Log]

- Purpose. Let a person find a prior or archived session by its workspace
  title from the native **Sessions** search box.
- Constraint. Independent workspaces can share a folder. Membership and
  titles have to come from the same registry revision and the same admitted
  host as the session row.
- Decision. Reuse the existing workspace registry follow and retain the
  titles of its descriptors beside its ownership map. Pass the resolved
  title to the existing metadata matcher. The existing derived membership
  rule applies to unarchived project-local sessions.
- Alternatives. A separate query would fetch a second registry snapshot.
  Matching a path could pick the title of a different workspace in the same
  directory.
- Effects. Typo tolerance, host scope, ordering and paging still apply.
  Hosts without a followed registry keep session-title and branch search.
  Archived sessions need an explicit registry membership for this field.
  The fake native regression covers an archived row, duplicate paths,
  and an admission change. The projection and search need no new RPC.


## Authenticated passive access

The lookup result retains a `sessions::Binding` (validated host name plus exact
node/session address). After W10 reserved `conversation_opened` for this seam,
its metadata/conversation reads and the log follow use `SessionAccess` instead
of alias-only commands. The link actor validates the live `NodeClient` identity
and captures it synchronously before dispatch; alias replacement refuses without
contacting the replacement. Lifecycle requests retain the same optional expected
node, preventing an archive/delete on an alias that changed after lookup. The shared `Machine.node` welcome identity now hydrates ordinary saved-host
opens too; already-bound deep links retain their original expected identity.
Legacy records without a hydrated identity keep their existing passive path. Queue/web refusals settle the exact pending read/stream.

Evidence so far: the standalone staged node workflow's first 11 tests pass
(in-memory ports only), and native view's full 870 tests pass. Node concurrent
archive exclusion and native scoped-read/follow changes are newer and still
require their exact-head checks. No full gate, capture or runtime parity claim.


Composer `/exit` and `/clear` execute immediately, as
`client-slash-commands/index.ts:17-36` and `panels/agent-panel.tsx:1579-1610`
specify; they do not reuse the menu's Archive/Delete confirmation dialog.
Vessel deliberately retains the visible session until authoritative archive
acknowledgement instead of optimistically closing/retargeting before the RPC.
Busy/refused/uncertain outcomes keep the session available with an inline error.
