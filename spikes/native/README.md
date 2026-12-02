# Vessel's native app (milestone 12)

The Vessel 1.0 GPUI desktop uses the separate `paseo-desktop` build and the Paseo daemon. Its backend and rollout criteria are described in the [desktop architecture decision](../../docs/adr/native-desktop-on-paseo.md). The node-based build is described below.

The native app ADR 0035 decided on and ADR 0036 makes the one experience
on every surface: the same UI crate on the desktop (Linux, Windows,
macOS) and on a phone (Android through the community mobile layer; the
host project is `android/`, track M's), with the page's look, words and
behaviour. It is a client of its nodes as the `vessel` CLI is: the same
node book, token files and device credentials, reached through
`vessel-client` (directly, or through a node's relay over the secure
channel; SSH routes come later).

This is a workspace of its own, outside Vessel's: Vessel's gate does not
build it, and its tree (GPUI's) stays out of the main lock file.

The native toolchain fetches pinned GPUI compatibility packages by HTTPS.
See the [GPUI build input](../release/patches/README.md#fetching-the-pinned-sources)
for the source and lockfile requirements.

## Vessel 1.0 daemon connection

The GPUI desktop connects to the Vessel 1.0 daemon through the native
Paseo client in `link/src/paseo/transport.rs`. The shell supplies the daemon
home and runtime, the link handles WebSocket admission, requests, events and
routed hosts, and domain modules translate session messages for the view.
The default daemon listener is `127.0.0.1:7767`. Use a separate daemon home and
loopback port in integration fixtures via `VESSEL_APP_HOME` and
`VESSEL_GPUI_PORT`. The default daemon home is `~/.vessel-app`. For a direct
connection, give `VESSEL_GPUI_ENDPOINT` and the trusted
`VESSEL_GPUI_SERVER_ID`, and optionally supply the password from a private
`VESSEL_GPUI_PASSWORD_FILE`. The transport requires TLS beyond loopback. The
[transport ADR](../../docs/adr/0128-native-paseo-session-transport.md) records
credential selection, identity pinning, reconnect and verification details.

After preparing the fonts as described below, start the GPUI desktop against
an existing Vessel 1.0 daemon:

```sh
cd spikes/native
cargo run --locked -p vessel-app --features paseo-desktop
```

Use **Hosts** to select a registered destination and **Projects** to select a
workspace. The status row shows the authenticated identity and connection
state. See the [shell ADR](../../docs/adr/0163-vessel-1-gpui-desktop.md) for how
the mounted views follow host selection and reconnect.

The hosted desktop workflow builds the checked-out native commit, starts the pinned TypeScript daemon in isolation, and records the installation and launch results. Linux and Windows packaging recipes
and the separate macOS workflow are described in the
[packaging guide](../release/paseo-desktop/README.md).

The desktop can route project folders and agent links to the authenticated
daemon, restore locally retained workspace tabs, and start the local
daemon on explicit request through the Vessel 1 CLI. The
[activation ADR](../../docs/adr/0164-vessel-1-gpui-activation.md) explains
the process and host ownership boundaries. Optional integrated witnesses
write separate ledgers alongside the baseline
[desktop flow gate](scripts/paseo-gate/README.md).

In **Files** on the configured local daemon, use **Choose editor** to save a
per-project choice, **Open workspace folder** to open the registered checkout
in the file manager, or **Choose local file** to browse files inside that
checkout through the system dialog. **Open in editor** on a text file opens
at its selected line or caret. Linux needs a working XDG FileChooser portal.
See the [workspace desktop actions ADR](../../docs/adr/vessel-1-gpui-workspace-desktop-actions.md).

Open **Hosts → Add host** to register a destination through the managing
daemon. The review shows the endpoint and, for a relay invitation, the
expected daemon ID and public-key fingerprint. **Pair device** shows an
invitation from the local or selected registered daemon. See the
[host setup ADR](../../docs/adr/vessel-1-gpui-pairing-and-registration.md)
for supported connection links, relay consent and the isolated gate cases.

Settings › Agents shows **Enable Vessel tools** and **System prompt** for
machines that advertise those controls at protocol 49. Tool injection applies
to future launches. The prompt editor fetches the saved text on Edit, and
Admin access on the selected machine is required to read or change it.
[ADR 0125](../../docs/adr/0125-native-host-agent-settings.md) describes the
connection boundary and the fake-fleet verification. **Resume agents after
restart** appears after a successful protocol-49 policy read. Turning it
on enables editing the resume prompt. [ADR 0127](../../docs/adr/0127-native-restart-recovery-settings.md)
explains how the card handles failed writes and read-back.

Invitation confirmation projects each route through the existing safe Endpoint
and Route view types. Prepared bilingual rows expose only endpoint and kind;
the Link's private decoded offer remains the unchanged effect input and never
enters Offer Debug output. This presentation is not authenticated identity
evidence or the pending ADR0097 secure receipt/book writer. See
`docs/plans/wp-e2-offer-presentation.md` for the reference and remaining scope.

The Settings machine picker shows saved book aliases. Hosts with the same
reported name remain distinguishable by their aliases, including while
reconnecting.

In Settings › Diagnostics, run App diagnostic. Once collection finishes,
each available machine has a Copy diagnostic action for its node report.
The action checks the connection that supplied that report.

The native process registers its first Shell in the one `app::host_windows`
registry. This keeps OS callback routing independent of desktop persistence and
node startup; callbacks must still validate their own source/context. The staged
live-root dispatcher and optional factory contract are described in
`docs/plans/shared-host-windows.md`; a missing factory is explicitly unavailable.


The Paseo desktop's Notifications and Usage pages use the selected host's
authenticated link. Notifications stays subscribed while its tab is hidden.
Usage reads when opened and explicitly refreshes the selected account or all
accounts. See [ADR 0134](../../docs/adr/0134-paseo-native-notices-usage.md)
for lifetime and writer-gate cases.
[ADR 0154](../../docs/adr/0154-paseo-native-os-notification-routing.md)
covers elected system notifications, local opt-out and authenticated agent
activation on the packaged GPUI desktop.

## Crates, and what may depend on what

| Crate | Owns | Must not | Depends on |
| --- | --- | --- | --- |
| `view` (`vessel-app-view`) | what a screen means: the board's lanes and phrases, a conversation folded from its records, the permissions waiting; **the words** (`view/src/text/`, the legacy area tables; `view/locales/`, the staged Fluent catalog of ADR 0039) | use any UI toolkit; do I/O | `vessel-proto` |
| `link` (`vessel-app-link`) | the nodes: the book, connecting, the session list, a session's stream, prompts, answers, pairing; the app's remembered choices (`prefs.rs`); a tokio runtime of its own, commands in and events out on bounded channels (a command the queue does not take comes back typed from `Link::submit`, and the app settles what waited on it in its own words: `app/src/unsent.rs`) | use any UI toolkit | `vessel-app-view`, `vessel-proto`, `vessel-client`, `vessel-rpc` |
| `kit` (`vessel-app-kit`) | Vessel's kit: the design system's tokens in both themes, the type scale with the faces embedded, the controls (button, choice, text field, Markdown), the window's chrome (title bar, window controls, resize edges), its glyphs | know about nodes or sessions | - |
| `app` (`vessel-app`) | the window, the routes, the areas (screens), the binary | name `gpui-platform` outside its entry points (`main.rs`; `web.rs` in a browser build); depend on `gpui-component` (the kit's); hold a sentence of its own (words come from `view::localization` or the remaining `view::Text` tables) | `vessel-app-kit`, `vessel-app-link`, `vessel-app-view`, `vessel-proto`, `vessel-app-log`, `vessel-app-updater` |

```
app ──> kit ──> GPUI (gpui-pre 0.3.10) + gpui-component 0.8.1 (text field, Markdown only)
 │
 ├──> link ──> view, vessel-client, vessel-proto
 │        └─(native testing only)─> vessel-rpc (one framed fixture)
 ├──> view ──> vessel-proto
 └──> vessel-proto; on the desktop vessel-app-updater, vessel-app-log (spikes/release)
```

The table is checked: `node ../../scripts/check-boundaries.mjs --workspace .`
compares the last column with every crate's normal and build dependencies
on `vessel-*` crates (in both directions), and holds the two tables below;
it builds nothing (`cargo metadata --no-deps`). A new edge is a change of
this table, with its reason in the same commit.

The direct Link-to-RPC edge exists only for the nondefault `testing` feature
(the App selects it only as a dev-dependency). Normal calls still go through
`vessel-client`; `testing::Scenario` supplies a bounded actual framed actor,
not a guard constructor or alternate production connection manager. Unit-only
assertion adapters remain excluded from feature builds. The exact boundary,
resolved-graph proof and lock invariance are in
[Devices fixture plan](../../docs/plans/wp-e2-device-fixtures.md).

### External crates with one owner

| Crate | Who may depend on it | Why |
| --- | --- | --- |
| `gpui-pre` | only `vessel-app-kit`, `vessel-app` | Nothing of GPUI's reaches `view` or `link` (ADRs 0035, 0036). |
| `gpui-pre-platform` | only `vessel-app` | The platform layer is chosen where the app starts. |
| `gpui-component` | only `vessel-app-kit` | The component layer (text field, Markdown) is reached through the kit. |
| `gpui-base` | only `vessel-app-kit` | The kit's field draws on its editing engine. |
| `fluent-bundle` | only `vessel-app-view` | The words live in `view` (ADR 0039); the app holds no sentence. |
| `vte` | only `vessel-app-view` | The terminal parser (ADR 0073). Only the grid decodes PTY bytes; the kit draws cells it is given. |
| `iana-time-zone` | only `vessel-app-link` | Native schedule forms use the device’s IANA zone before a machine fallback. The lookup can touch OS files and runs off the actor’s async path. |
| `tokio` | never `vessel-app-view`, `vessel-app-kit` | `view` does no I/O and `kit` draws; the runtime is `link`'s (and the app's entry). |

### Names only some files may use

| Names | Crate | Where | Why |
| --- | --- | --- | --- |
| `vessel_rpc` | `vessel-app-link` | only `src/testing/peer.rs`, `src/history/peer.rs` | Scenario framing uses the shared testing peer; the existing History unit peer remains allowed. Neither is a production connection path. |
| `gpui_platform` | `vessel-app` | only `src/main.rs`, `src/web.rs` | The desktop's and the browser's entry points pick the platform; screens draw through GPUI and the kit. |
| `std::fs`, `std::net`, `std::process`, `std::env`, `std::thread`, `tokio` | `vessel-app-view` | only `build.rs`, `build_support/` | What a screen means is computed, not fetched; the build script reads the catalogs at compile time. |

Nothing of GPUI's reaches `view` or `link` (ADR 0035, 0036): the browser
track compiles them to WebAssembly, and the layer under the kit can be
replaced without touching them.

The link's wasm32 build has its types without its calls. A `Command`'s
or `Event`'s payload (an `Act`, a workspace `Ask`/`Answer`, a start's
types, `NodeName`) builds on both targets. Everything that reaches a
node through `vessel-client`, tokio's runtime or files carries
`#[cfg(not(target_arch = "wasm32"))]`: whole modules where they are only
calls (`connections`, `dispatch`, `workspace::{calls, follow, run}`), and
single items and imports where a file mixes both (`session.rs`,
`workspace/{mod, start, pulls}.rs`). `web.rs` answers every `Command`
from the demo fleet or refuses it the way a node refuses something it does
not support. In a browser, `NodeName` is a twin of the desktop's over the
view's `machine_book::Name`. The app follows the same rule. The updater's
twin (`update_off.rs`) stands in for `update.rs`. Where a screen reads a
desktop-only crate or module (`vessel-app-log`, `dirs`, `motion`, link's
`drafts`), a `let` or statement carries the cfg and the browser gets an
empty value or nothing. The native gate does not build wasm32, so a change
to the link's commands or modules, or to a screen's use of desktop-only
crates, is also checked with `cargo check --locked -p vessel-app-link -p
vessel-app --target wasm32-unknown-unknown`.

Settings' agent discovery remains in `view::agent_status` (the page's
fixtures). `agent_status::readiness` separately describes the node's
installation, conversation support and authentication facts from
`agent.status` (ADR 0032). Unknown sign-in is never inferred from a
successful handshake; installer offers target only the missing part.
Its row explanation includes a typed short badge and keeps the machine's
diagnostic separate from translated instructions. Sign-in help is typed
as labelled account, command and method steps, so a screen can copy the
exact node-provided command without inventing a login flow.

Provider-removal preparation stays in `view::agent_status::removal` and
reuses the existing machine-page tickets. Agent snapshots retain the
reporting `NodeId`, so a reused book name cannot stand in for identity.
The prepared request is not yet connected to a destructive call or control.

The kit field keeps its editor factories and weak IME registry in
`field.rs`; the shared `field/events.rs` owns its original subscription,
`field/editability.rs` its one editability API, `field/presentation.rs` the
form/composer shells, and `field/styles.rs` token projection. Original public
entry points are re-exported unchanged; composer hooks retain their contract.

Machine presentation policy lives in pure `view::hosts`: an explicit badge
choice takes precedence while the managed-local-machine lookup is pending;
only the automatic choice waits, then hides local or names remote. These
values own no credentials, persistence or UI paint and never replace the
client's authenticated identity. E1 wires their consumer separately. The
separate `hosts::Label` validates Unicode display text using the source's
outer-whitespace rules; it is never parsed as a CLI alias or authority.

The existing agent-option query/cache method lives in private native
`link/src/options.rs`; the root actor still calls it for `Command::Options`.
Its module split changes no request, cache order or event.

The link's crate root is kept under the 500-line budget so every package
can register without growing a listed file: `Command` lives in
`link/src/command.rs`, `Event` and `KeptLists` in `link/src/event.rs`
(both re-exported from the root), the actor's command dispatch
(`State::handle`) in `link/src/dispatch.rs`, and its refresh and
connection (`refresh`, `connect`, `hand_kept`, `keep_commands`) in
`link/src/refresh.rs`. A package adds its variants and its dispatch arm
there, its own module and hub with one line each in `lib.rs`, and its
logic in its own module.

Data flow: `link` lists every book node's sessions every two seconds (the
page's cadence) and sends a `Fleet`; opening a session follows its log
from the start and sends its records, which the shell folds in batches
into `view::Conversation`; the areas draw the result. Everything a person
does that reaches a node is a `link::Command`.

Draft creation has a correlated local state machine in `view::creation`.
Its ticket also identifies the attachment owner's prepared payload. The
`link::creation` boundary keeps resource registration separate from the first
message, so a delivery failure cannot imply that no session exists. Route
ownership is relinquished when the person leaves; a late completion may
update the registry but cannot take another route. New creation labels live
in the English/Korean `creation.ftl` catalogs; screens compose the kit's alert.
This local boundary adds no node RPC. Durable workspace receipts and terminal
profiles are the additive contract of ADR 0091 and depend on ADR 0082's sole
workspace registry.

The command palette's matching lives in the shared pure `view::matcher`
module; its cursor and result bands stay in `view::palette`. Provider
catalogs reuse the same parsed `Query` and opaque ordered `Score` with
their visible name/id fields. Each query token must match a visible label/subtitle or hidden
keyword; subsequences stay within a word. Visible matches rank first,
command groups rank by relevance, and session navigation follows below
them by match tier and last activity. Before searching, only five recent
sessions appear; archived sessions are excluded. A query resets selection
to the best result; passive fleet updates retain identity and do not
scroll. The app only supplies entries, draws kit rows and reveals the
selection when the person types or presses an arrow.

Git action preparation lives beside the code panel's existing models in
`view::workspace::git`: commit scope and validated message, branch
create/rename/switch, per-file index actions, discard decisions and stash
identity. It reuses `workspace::git_quick` and the workspace's refusal
words, and produces the existing wire requests for `link::workspace`.
The node remains authoritative; preparation never runs a local git
command. The G1 delivery notes are `docs/plans/backend-m12-g1.md` in the
repository root.

In the Vessel 1.0 GPUI shell, choose a workspace in Projects and open
**Changes** for the current branch and working diff. The comparison picker
offers Uncommitted, Committed and All changes. Click a file header to fold
it, and use **Refresh** after an external edit. The branch picker searches
the daemon and switches a clean checkout. **Commit changes** takes a message
and offers **Commit staged** and **Stage all and commit**. The message stays
in the selected workspace after a refusal. The adapter and isolated gate
cases are recorded in [ADR 0135](../../docs/adr/0135-paseo-desktop-changes.md).

Review comments on the Changes diff (ADR 0124) live in
`view::workspace::review`: Paseo's draft key (machine, root, comparison,
base, white space), its comment shape and its reducers, bounded (200
comments a key, 64 keys, 1 MiB of bodies, the oldest out first) and kept in
the drafts document beside the text drafts; a document from before them
reads with none. `app/areas/workspace/code/review/` holds the one open
editor and the actions on the comments; its `rows.rs` draws a line's "+",
its thread (edit, delete, the editor) and, on a phone, the sheet.
`view::workspace::review::snapshot` builds ADR 0124's `PromptReview` from
the comments and the diff rows read (Paseo's
`buildReviewAttachmentSnapshot`); `review/offer.rs` keeps the open session
composer's review pill (`ContextAttachment::Review`) in step (a press on
it, named "Open review attachment" as Paseo's, opens the panel's Changes),
and `review/feedback.rs` is "Send feedback (N)" (state rules in
`view::workspace::review::feedback`), sent on the composer's context path
so an older node reads the same text; `review/feedback_draw.rs` draws its
notice (an alert to a screen reader, as Paseo's), the phone's floating
button and the list's room under the button.

## Durable session history and lifecycle

`view::sessions` selects chronological metadata history, date buckets, local page
windows and correlated lifecycle/navigation requests. History opts into the
shared matcher's bounded typo mode and adds the workspace title from the
host's existing registry follow. The match uses the session's exact workspace
membership. Command and catalog defaults remain exact. `link::sessions` resolves
an authenticated node ID to a saved connection and reads `session.get` without
starting an agent. Its lifecycle worker reuses the existing session RPC dispatcher
and adds a correlation ID and finite outer deadline. An uncertain mutation result
never causes automatic retry or local tab removal.

`app/areas/sessions` owns the Sessions screen, host selector and lifecycle
confirmation. The history row's **Copy session link** uses the same
authenticated lookup as desktop navigation and leaves the list visible.
Existing board archive and pin actions retain their owner. Manual
navigation invalidates pending deep-link and post-archive navigation, while a
successful acknowledgement still updates the target's fleet metadata. Composer
exit/fresh operations archive before changing screens. Package validation uses the native gate and an isolated fake fleet; current
package evidence is recorded in `docs/plans/wp-sessions.md`.

## The app's layout

```
app/src/
  main.rs          the window (the kit's chrome), language, theme
  shell.rs         the window's state: route, fleet, prefs, areas; link events dispatched; the frame
  routes.rs        THE registry: `Route`, what draws each, what arriving does, the sidebar's list
  chrome.rs        what is in the title bar (the mark and label; the update's status at the right)
  update.rs        the updater (track R's crate) on the shell: its state followed, check now,
                   automatic or only when asked, restart into a new build, "Updated to …" once
  brand.rs         the brand's drawing behind the content panel (ADR 0059): the screens report
                   their boxes while laid out, the backdrop draws the same frame; the first
                   message's journey; brand/avatar.rs, the agent message's avatar
  areas/
    mod.rs         one `mod` line and one field of `Areas` per area
    common.rs      pieces several areas draw (a frame's title, its foot, a session's colour)
    draft/         the new chat: Paseo's composer card, its pickers (pickers.rs), the
                   step of Paseo's ladder the card's width allows (density.rs), the
                   features as controls or as Paseo's features sheet (features.rs)
    session.rs     a session: the conversation and the composer in Paseo's one chat
                   column (at most 820 wide, 16 from the edges), permissions, stop
    terminal/      terminal-session lifecycle, background replay, appearance and
                   cursor presentation, and the bounded scroll viewport; adapts
                   view's parser/grid to the kit's single terminal_grid renderer
    terminal_tabs/ a workspace's shells as tabs (TRACKER 481/482): create, follow,
                   keys/IME/paste through one sender, size claim on focus, Paseo's
                   states, the close confirm, list reconcile; reuses terminal/'s
                   grid, colours, replay and wheel (docs/plans/t2-terminal-tabs.md)
    composer/      what the composers share: an agent's lists kept and refreshed
                   (offers.rs), a running session's controls (running.rs, modes.rs),
                   the `/` menu (slash.rs), drafts and recall (drafts.rs), files
                   attached and sent (attach.rs, files.rs), sent images' pictures
                   and a sent prompt's context and review pills, which open
                   nothing, as Paseo's (sent.rs; ADR 0124); a context pill goes
                   as a `context` block to a node at protocol 46, as text before
                   (view composer/context/wire.rs, link attachments/submit.rs)
    about.rs       About as Paseo's settings section: the version, the app's updates
                   (Paseo's words), automatic updates (a switch), the log file; and the
                   note shown once after an update
    onboarding/    desktop first-run setup and Settings › General reopening;
                   uses view's step model and link's client-local prefs writer
    pair.rs        adding a machine: Paseo's paste-link modal, then its host
                   confirmation, over the new chat
    board.rs, archive.rs, sidebar.rs
```

### Workspace panes and session resources

`view::layout` owns typed targets and keys, validated split tree, placement,
compact sheets, close plans and durable projection. `areas/layout` is the sole
native frame/renderer registration point, reusing kit tabs, menus, buttons and
resize gestures. Feature areas own their content and backend lifecycle. No
feature creates a parallel pane manager. The native adapter currently retains
an explicit session-route bridge until authoritative workspace resolution is
available; equal paths never imply equal workspace identity.

Returning to a session-backed workspace restores input for the tab selected in
its retained layout. The frame's pane or sheet projection determines the
selection. Terminal focus waits for the renderer and rechecks the workspace and
stable tab ID before taking input, since navigation can change in between.
Closing a selected terminal or local tab uses the neighbour already chosen by
the layout and restores its input through the same path.

The reviewed session resident contract is in
[`wp-layout-residents.md`](../../docs/plans/wp-layout-residents.md).
`view::residents` defines the pure per-window admission/focus/lifetime table and
per-attempt reply fences. It contains no GPUI state or connection identity cache.
The current SessionView and ConversationArea globals remain the only live product
owner while concrete owner adapters are prepared; the coordinated cutover must
remove those globals and the single follow together. Pure core tests do not prove
multiple agent panes work. The staged sole `SessionResidents` container validates full
contexts and binding/ticket ingress. Its single-slot minter plans a real tab before
the scoped factory, rechecks current membership, and refuses implicit eviction.
Independent lease retirement still invalidates tickets after a refused switch.
The staged bundle now moves one Requests controller and one Lifecycle controller
beside the actual session and conversation. Lifecycle begins Loading, and concrete
owner holds block clean removal even when an older table marker says Ready.
Follow retirement updates these same controllers before the caller's callback;
record intake offers exact resolution records to the same Requests controller.
These fields do not supply transport validity or the expected-stop Window phase.
The literal test gate remains until converted globals and raw ingress are removed. Package details and evidence limits are in
[`wp-layout.md`](../../docs/plans/wp-layout.md).

### Adding a screen (an area)

1. Its meaning in `view` (a module of its own, ported from the page's
   `web/src/data/...`, with the page's test cases as its tests: same
   inputs, same outputs; fixture files used by path, not copied).
2. Its node calls in `link`: a `Command` variant, an `Event` variant
   when it answers, the call in `State::handle`.
3. Its words in `view/locales/{en,ko}/<area>.ftl`, both languages with
   the same variables and context comments. The English file generates
   the typed API; use `shell.words.<area>()` for the prepared catalog.
   Format messages with values in view when their data changes, retain
   typed data to retranslate an existing outcome, and borrow plain labels
   when rendering. Follow [the translation guide](view/locales/README.md).
   An active area's existing Rust table stays with its owner until its
   coordinated migration; `shell.t` adapts those remaining areas together.
4. Its screen in `app/src/areas/<area>.rs` or `app/src/areas/<area>/`:
   a state type (fields: `TextField`s, choices), an `impl Shell` block
   for what a person does there (methods on the shell, so a click reaches
   the link, the fleet and other areas), `pub(crate) fn render(shell,
   tokens, …) -> Div`, and `arrive` if arriving focuses or settles
   something.
5. Register it: one `mod` line and one field in `areas/mod.rs`, one
   variant and one arm in each match of `routes.rs`; `Route::NAV` if the
   sidebar lists it. An event from the link for it: one arm in
   `Shell::on_event` (`app/src/shell/events.rs`) calling the area's method.

Settings areas with nested pages can supply a scroll identity at the
`scroll_id` slot next to their content registration. Agents uses one for
its machine list and one per agent detail; a detail’s offset therefore
cannot hide a different page’s title. Other sections retain their existing
scroll identity. This is the frame’s one outer scroller, not an area-local
parallel page layout.

The Devices page keeps invitation text outside text fields: only an
explicit reveal projects it for up to thirty seconds or until expiry,
whichever comes first. Copy, focus loss and navigation mask it. Its pure
state and stale-response tests live in `view/src/devices/`. Device rows
have one access/last-use hint; exact pairing/last-use dates and all scopes
stay in their tooltip and in the read-only details opened by the row, so
touch does not depend on hover. Details and revoke use one view selection
rule and never open a revoked/missing row or replace a pending confirmation.
Ordinary paired rows have no repeated state badge.
Devices binds its public data and callbacks to the authenticated NodeId and
an actor-lifetime admission generation. The existing connection registry in
`link/src/connections.rs` owns parsed book bindings and retirement; it is
independent of whether reading sessions succeeds. A reload, observed binding
replacement, successful rename/forget or transport loss retires old work.
Confirmations additionally carry a distinct, non-reused intent. Requests and
replies keep the same context; neither an alias lookup nor a late reply can
retarget an operation. The contract and explicit observation limits are in
`docs/plans/backend-m12-device-targets.md`. Effective scopes remain
queried through the existing device.self call, correlated by Page Context and
request ticket. Only a validated reported Admin grant exposes management;
Admin without session Read remains independent. A failed session
read is no substitute.
The area's `devices/row.rs` composes the shared row/button so a wrapped
badge/action group retains its trailing edge; its bounds cases live beside
it (verification status is in the G4 notes).

Settings lists Paseo's sections in Paseo's two groups and order
(`view::settings`: App, then the chosen machine's, Paseo's Host, headed by
the machine picker; Paseo's `desktopOnly`/`webOnly` per surface). A
section registers its renderer once, in `settings::sections::page`; a
section without one is not listed (no placeholder pages), so the list and
the pages cannot disagree. State and event slots are added only when needed.
Appearance's content-width field and presets update the same chat and
composer column. Values are bounded in the view model and saved through
the local preferences writer. Reset restores a default-following choice
so a later change to the application's default does not carry a stale
explicit number. Legacy width preferences still open with the result the
person originally chose. The numeric override belongs to this native app.

Overview and Connections share one read of the machine book
(`settings/book.rs`, asked while either is shown); a route reaches the
screen as its endpoint only (`view::connections`).

Sync is read-only: `link::sync` projects manifests into names and metadata
before a UI event exists. Partial failures remain explicit; secret values
and tool transport settings have no field in its screen model. Local
commands use the kit's `settings::code_row` and trailing copy button; the
app never executes them. Member rows keep one compact version/report hint;
conflict paths and the received-copy suffix live only in the following
alert. The home row's actual composition has a GPUI bounds regression in
`app/src/areas/settings/sync/frame/tests.rs` (no app shell or node starts).

### Adding a kit control

One file per control in `kit/src/` (`widgets.rs` holds the smallest),
drawn from `Tokens` and `Type` only, exported from `kit/src/lib.rs`. A
control another track could need (a menu, a dialog, a sheet, tabs, a
tooltip, a virtual list) is the lead's to write: ask through the
coordinator first, so two tracks do not write two.

A dialog can carry Paseo's sheet-header search row under its title:
`SearchField::header_search` makes the typed `HeaderSearch` from the same
one-line engine and `DialogContent::with_header_search` places it
([`shared-dialog-header-search.md`](../../docs/plans/shared-dialog-header-search.md)).

`settings::selectable_code_row` is `code_row` with a value the pointer can
select and copy (Paseo's `DetailRow` values are `selectable`), drawn by the
kit's `plain_text`
([`shared-settings-selectable-code-row.md`](../../docs/plans/shared-settings-selectable-code-row.md)).

Every kit button is announced as a button named by its words; the dialog's
close button and the sheet header's back arrow take their names from
`set_control_names`, which the app calls with its catalog's words; a pending
button is `ButtonConfig::loading()` through `button_control`
([`shared-control-accessibility.md`](../../docs/plans/shared-control-accessibility.md)).

The pane header is Paseo's + | maximise/restore | …: "+" opens the new-tab
menu (the view's launch `catalog`), "…" the split menu; menu rows and toolbar
tooltips show bound chords, and a pane goes with its last tab
([`shared-pane-header-menus.md`](../../docs/plans/shared-pane-header-menus.md)).

`kit::icon_chrome` owns the closed small-Toolbar and sidebar-Footer frame
profiles. `ToolbarButton` keeps its disabled callback guard and tooltip wrapper;
the sidebar package owns the Footer wrapper. The lower frame grants no input or
effect admission. Its extraction and Footer profile are source-only until their
own VM checks and review, as recorded in
[`shared-icon-chrome.md`](../../docs/plans/shared-icon-chrome.md).
Its third profile, `Viewport`, is a zoomable viewport's floating action
(surface2 plate, muted glyph turning foreground on hover, owner-supplied
`Presence`); `chrome::controls_corner` is the window-controls corner a
full-window overlay leaves uncovered
([`shared-viewport-chrome.md`](../../docs/plans/shared-viewport-chrome.md)).

A settings screen (About now, the settings track's sections later) is
built from `kit::settings`: Paseo's section with its small title, the
card, a row with its title and hint at the left and its control at the
right, and Paseo's switch; buttons are `kit::button` (accent) and
`kit::outline_button` (Paseo's outline).


The kit's `qr.rs` draws a supplied module matrix on a white tile in both
themes, with a four-module quiet zone. `view::devices::qr` encodes with
`qrcode` 0.14 (MIT OR Apache-2.0, default features off); neither layer
writes a matrix or a link. QR and text share the invitation reveal gate.

`kit::button_with_kind` is the shared entry: typed primary, secondary,
destructive and ghost kinds plus enabled/disabled state. Destructive fill
and border use `neutral.destructive`, text its separate foreground. Ghost
has transparent fill/border and muted text, turning foreground on hover;
filled kinds set no hover override. Pressed is 85% and disabled 50%.
Disabled callers attach no handler. The existing bool `button` delegates
and stays until the lead retires it after moving its callers.

`kit::breakpoint::TOUCH_TARGET` is the shared minimum touch target;
screens take gaps and insets from `kit::theme::spacing`.

`kit::assets::Glyph::CalendarClock` is the shared scheduling mark: an
original calendar and clock on the kit's 24-unit, 1.5-stroke line grid.
Navigation and empty states use this one registered vector.

`PanelLeft` is the desktop sidebar mark. `MenuCompact` is the compact
sidebar's original 16×12 vector: two full bars and one half bar, each 1.5
high. Its filled round rectangles keep the painted footprint exact; legacy
`Menu` and `PanelRight` are unchanged.
`Upload` and `Download` are the shared transfer arrows/trays for push/pull,
with the ordinary line grid at action 16/menu 14; legacy ArrowUp/Update stay.


Shared action glyphs also include `Trash2`, `ArchiveRestore`, `Minus`,
`GitBranchPlus`, `Commit` and `Undo2`; existing `Pencil`/`Archive` stay.
Each is registered once in `assets.rs` on the same 24-unit line grid.
`Gauge` is the shared Usage navigation dial (16/20); `PackagePlus` is the
catalog fallback (20). Both are original24-grid/1.5-stroke drawings, appended
without replacing older vectors or adding aliases.
`outline_button_with_glyph` puts one before an outline button's words
(Paseo's `leftIcon`: 14 square, the button's 8 gap, glyph and words in one
tone), as Settings › Overview's Remove draws its Trash2.

`kit/badge.rs` supplies Paseo's StatusBadge for every area: typed success,
warning, error and muted variants; small and extra-small sizes; optional
leading content; semantic status tokens separate from board lane colours.
Labels remain whole and explanations belong below their row.

`kit/split_button.rs` supplies Paseo's joined primary action and caret:
26-point pointer / 44-point touch geometry, shared busy spinner, disabled
primary, and `menu_right` for the menu aligned to the caret's right edge.
The caller owns its actions, labels and menu state.
Each explicit menu opening has a private render lease: callbacks retained from
a prior opening or replaced state stand down before state, focus or action
changes. See `../../docs/plans/backend-m12-menu-render-lease.md` for the lifecycle
and headless GPUI proof boundary.

Picker rows retain `Leading::Glyph` at 16 points; `Leading::SmallGlyph`
is the explicit 14-point slot used by Paseo’s branch switcher.

`kit/toolbar_label.rs` supplies Paseo’s compact current/base branch trigger:
12-point muted label and caret, highlighted fill, typed open/disabled state,
and explicit single-line or wrapping text. Composer pills keep their shape.

Provider error detail follows Paseo's fixed palette red[300] through
`Tokens::status().red_300`; its semantic status dot still uses the ordinary
status error signal. Areas use the shared token rather than a local colour.

`kit/alert.rs` supplies Paseo's five notice variants and four density sizes,
with optional title, wrapping description and an indented action. It uses
existing semantic/neutral colours and palette blue 300 / amber 500 in
`theme/status.rs`; a notice has no focus or click behaviour. Pure logic
returns `view::alert::Variant`, mapped once by `app::badge::alert_variant`.
Its glyphs are the kit's own embedded drawings, as in `assets.rs`.
`alert::host_errors` is the same frame's named partial-host-error
presentation, after Paseo's schedules screen: one wrapping message per
host, neutral border, palette red 300, 12-point type and padding, 4-point
stack gap, 8-point radius, and no icon. The caller supplies localized messages and decides
visibility; existing Alert variants and sizes keep their defaults.



`kit/dialog.rs` accepts a clonable close closure so Escape, the scrim and
the close glyph retain the caller's decision identity. Function-item callers
keep their existing behavior; stale-decision policy stays with the feature.

`kit/focus.rs` provides one weak, once-per-open return policy for controls.
`DialogState::dismissed` acknowledges an actual close after the feature's
pending/stale guards; it preserves a newer focus and clears the old cycle.
Unadopted unit-close callers keep their prior behavior until they call it.

`kit/dialog.rs` keeps a fitting dialog at its natural size. When its
content exceeds the card's existing height limit, only the body scrolls;
the heading and footer actions retain their size and remain reachable.

`kit/command.rs` supplies Paseo's Command Center pieces. The canonical
`command_row_parts` renderer accepts semantic prose and code-path captions
with separate UTF-8 marks; the existing plain-row APIs delegate to it.
The kit validates ranges and merges overlaps; matching/ranking stay in
`view`. Paths use the existing code face and code-size preference at 12/16,
while their prose prefixes use the interface caption metrics.

From an admitted workspace, **Workspace actions** opens a focused page for
Copy workspace path and Scripts. **Back** and **Escape** restore the parent
query and the previously selected result by identity. When the prior result
has disappeared, the current ranking supplies the first selectable row. The
page keeps the original node, connection generation and open session, so a
replaced connection can leave the page without inheriting its actions. The
existing search field owns keyboard focus across the transition. At the root,
Escape closes the palette and returns focus to its opener.

A host opts into persistent `CommandState` and `command_frame_animated`
for the desktop entering fade (the motion tokens' surface length and
curve) and the shared `sheet::snap`
60/90% stops, pan-down dismissal and content-scroll handoff. The static
entry point and existing edge-sheet API remain available. The desktop
panel has no exit animation: Paseo's Command Center unmounts its Modal
at close (`command-center.tsx`, `if (!state.open) return null`), so only
the entering curve runs. The compact sheet closes with its spring, and
its backdrop keeps input until it is gone, as `sheet-backdrop.web.tsx`
keeps its target until the portal dismisses. `CommandState::is_open` is
the logical state (input and focus); the host presents and samples
state, restores prior focus once at close, and stops drawing only when
`CommandMotion::hidden` becomes true. A zero-height window waits for a
resize instead of requesting frames. Direct dragging remains available
with the App's reduced-motion flag; springs and fades finish at once.
The App supplies this flag. On Linux/FreeBSD its portal follower reads and
subscribes to the system preference; `VESSEL_APP_REDUCE_MOTION=1` or `0`
forces the flag for one execution and skips that follower. Nothing is
saved. Actual OS startup/live-change behavior remains unverified here;
Windows/macOS system following is still absent.

GPUI provides pointer coordinates and native capture, but no recognizer
velocity: a bounded 100 ms/eight-sample history supplies release velocity.
The shared spring follows the installed Reanimated helper (including its
64 ms delayed-frame cap); its numeric fixtures were sampled from that
helper.

`kit::settings::row_titled` is `row_at` with the caller's title element
(a title with Paseo's `SettingsInfoTip` beside it); `row_at` builds its
text title and delegates to the same private body.

`kit::settings::section_with_trailing` is the shared section head with an
optional trailing action (Paseo’s `SettingsSection`); `section` delegates
with no action. Areas supply the action’s state and tooltip, rather than
copying the heading/card gap into another header. `row_with_content` is
its row frame for custom contents (such as a provider’s mark and inline
status); ordinary `row_at` delegates to the same padding, border and
compact wrapping frame.

`kit::skeleton::pulse` owns one mounted animation phase. Its draw closure
receives one `Opacity` to pass to every `shape`; only the neutral surface2
shapes fade, leaving cards and borders solid. Callers supply typed shape
sizes/corner steps and compose existing settings/card frames. The pulse
stops scheduling frames when unmounted; reduced motion follows GPUI.

`kit::popup::appear` is how a floating surface arrives (the owner's word
39): from clear to solid and four points below its place, over a length
from `kit::motion` on its curve; menus, a combobox's list and tooltips
use the quick length (Paseo's menu enters in 150 ms), dialogs, sheets and
toasts the surface length. Nothing plays on the way out: Paseo's desktop
popovers, menus and dialogs unmount at once. `popup::fill_in` fills the
row a list's keyboard position arrives on over the quick length. Held
motion (Animations off, reduced motion, a software renderer) draws every
end state at once (GPUI's `with_animation`).

`TextField::form_multiline` uses the same input state and form shell as
the kit's existing fields: Enter starts a line, Mod+Enter submits, and
after twelve lines the editor scrolls. Its marked-text regression also
exercises the composer; platform input-method support remains shared.

`kit::field::composer_hooks` gives a composer's screen what Paseo's
composer needs of its text: `caret`, `selection`, `replace_range` and
`replace_all` (byte offsets; one undoable edit, the caret after it),
`on_edit` (after every edit), and `hooked`, which offers Up, Down, Enter
(alone), Tab and Escape, and a paste of images or files, to the screen
before the text sees them. `KeyAnswer::Pass` leaves everything as before
(Enter sends, Tab indents); `Taken` stops the key. An input method
composing is never asked. Screens take a key only while their menu shows.

The permissions modes' marks are Paseo's shield family on the kit's own
`Shield` outline: `ShieldPlus`, `ShieldCheck`, `ShieldOff`, `ShieldEllipsis`
and `ShieldAlert` (`assets.rs`, the 24-unit 1.5-stroke grid). A list row
draws one in the foreground with `Leading::Mark` (Paseo's mode rows);
`Leading::Glyph` stays muted. `cargo run -p vessel-app-kit --example
shield_marks` with `GPUI_X11_SCALE_FACTOR` draws them beside `Shield` at
14, 16 and 20 points, off the pixel grid, for the scale check.
A list in which any row leads with a mark keeps the mark's column on every
row (an empty one where a row has none), so labels share one left edge;
agent lists, whose marks are the agents' own widths, are left as they are.
`ComboHeader::note` is a muted line above a list's rows: the composer's
lists say there that the list shown could not be refreshed.

What each agent on each machine offers (its models, efforts, modes, on/off
options) is one store, `view::offers`: shown at once when a control opens,
refreshed behind it (on open, at connect, when a machine's agents change;
one request per agent in flight), laid over an open list at the edge away
from its anchor so the rows shown stay put (the list's keyboard highlight
follows its row). The link keeps the last lists on the device between runs
(`link/src/offers.rs`: `agent-options.json` in the app's state folder,
owner-only, versioned, bounded, keyed by the node's id) and hands them over
when a machine connects. `docs/plans/backend-m12-composer.md` has the
rules and what was followed from Paseo.

A composer's text that was not sent is its draft (per session, and the
new chat's): put back when the composer comes back and kept on the device
(`link/src/drafts.rs`: `drafts.json` beside the agents' lists, owner-only,
versioned, bounded; a file that does not read is set aside as
`drafts.json.unread`). Up and Down in an empty session composer recall
the messages sent in it, newest first.

`kit::attachment` is Paseo's `AttachmentPill` and `AttachmentFrame`: a
file attached to a message as a 48-high pill (an image's picture, any other
file's name over its kind), a remove button at its top left in a composer,
none in a sent message, and Vessel's own progress bar and trouble edge for
a file on its way to the node.

`kit::autocomplete` is Paseo's `Autocomplete` (the composer's `/` and `@`
list): rows drawn best last (nearest the text), the chosen one on
`surface2`, a chosen command's card above the list, the loading, empty and
failed states as one muted line; at most 220 high, scrolling, the chosen
row kept in view. `cargo run -p vessel-app-kit --example autocomplete`
with `VESSEL_AUTOCOMPLETE_SCENE` (`commands`, `long`, `files`, `empty`,
`loading`, `failed`, `scroll`) and `VESSEL_APP_THEME` draws each state.
The list takes a `Motion` (an easing and a length) from the screen, which
reads the app's one set of motion tokens; the kit has none of its own.

`Tooltips::on_code` keeps the tooltip’s existing chrome and placement but
uses the code face for a whole path or hash. Existing `on` stays body text.

`kit::form_summary` supplies GOAT’s branch/files summary and fixed file-list
inset. Static outer edges keep the content geometry and never take focus.

Toasts are Paseo's (TRACKER 802): one at a time. `view::toasts` holds one
slot; a new toast replaces the one up and runs its own keyed, monotonic life
(success and copied 2.2 s, Info guidance and errors 3.2 s), pausing and
resuming the remainder on hover; a replaced toast's wake, hover or dismissal
cannot touch its successor. `kit/toast.rs` draws Paseo's `ToastCard`: no
close control, a leading mark per look (success `CircleCheck` in the accent,
copied in the foreground, Info16 for the git guidance, an error's `Alert` with
a destructive hairline), as wide as its words in Paseo's boundary;
`toast_layer` places the one card under the title bar.
A copy says so as Paseo's copied toast (TRACKER 804): `Shell::toast_copied`
words it "Copied {label}" / "{label} 복사됨" (`layout-copied`, Paseo's
`common.states.copiedLabel`) with Paseo's labels (Agent ID, Terminal ID, File
path, resume command, Workspace path, diagnostic) and, for Vessel's own copies,
sentence-case ones in the same pattern (Session link, Preferences path); the
sidebar's row copy keeps Paseo's own sidebar words, "Path copied". The session
bar's Copy ID is Paseo's "Copy agent id". The diagnostic, session link and
preferences path copies were frame notices that re-worded on a language
change; a toast, as in Paseo, is not re-worded. Copies Paseo leaves silent
(the explorer's paths) and inline states (the pairing link) stay as they are.

The system's notifications are ADR 0114's. `areas::notify` diffs each change
of the fleet (`view::notices`) and applies Paseo's rules (`notices::announce`):
- a notice is told unless the window is active and showing that session;
- a failure is never told;
- Settings › Notifications chooses the system notification, the sound, both or
  nothing.

The notification goes through GPUI's system notification API (Linux D-Bus,
Windows toast; none on macOS). Its tag is opaque and mapped in the process, so
a click activates the window and opens the session. The sound is the page's
two tones, played by link (`link::sound`, `cpal`, Linux and Windows). The
window's title counts the notices since the window was last active. One open
app does not know of another, so each may notify until the node's claim
(ADR 0089, TRACKER 815) decides one recipient.

Settings › Plugins is ADR 0115's, as Paseo's host Plugins page: the trust
notice, the machine's "Enable plugins" switch (`node.set_settings`'
`plugins_enabled`), install from a directory, each installation's switch and
"…" menu (Logs, Reload, Remove with its question) and the logs dialog. Its
decisions are `view::plugins` (the page's state order, which answer belongs to
which request, what to ask next); `link::plugins` asks the node; the area
draws (`app/src/areas/settings/plugins/`). The page opens for a machine and
its connection while the section is shown, and long-polls `plugin.watch` to
list again on a change (Paseo's `plugin_catalog_changed`). A machine below
`PLUGINS_PROTOCOL` shows "Update this machine to manage plugins" and is never
asked. A plugin failure shows the node's own words (Paseo's error message):
they are about the person's own code on their own machine.

A machine's plugin items (ADR 0115, "Catalog and invoke") are Paseo's client
registry for the window. `view::plugins::Catalogs` holds each machine's last
`plugin.catalog`. It decides what to ask: read the catalog, long-poll
`plugin.watch` from its generation, and read again when the generation moves.
`app/src/areas/plugin_items.rs` sends those calls on each fleet change. Their
answers come back as `Event::PluginCatalog`, apart from the Settings page's
calls.
- A watcher belongs to one connection. A failed call waits 5 s and reads
  the catalog again; a watch that brought nothing new waits 1 s before the
  next (`view::plugins::catalog::watch`, the page's `followPlugins`).
- An offline machine keeps its catalog. A machine taken out of the book loses
  it.
- Command Center (the palette) lists each plugin's items in a section titled
  with the plugin's id, after the app's own groups (`PaletteGroup::Plugin`).
- The session composer's `/` menu offers the session machine's plugin slash
  commands, after the built-ins and before the agent's own. A submitted
  `/name args` runs the plugin's method with `{arguments}` and the session as
  its context, and the composer empties.
- Items appear only where the catalog says the caller may invoke
  (`may_invoke`, Admin devices), and only in the context they declare.
- A method's failure is a toast in the node's words. Success says nothing, as
  in Paseo.

- The workspace header on desktop and compact layouts shows direct
  actions that running plugins register for its workspace. Pressing one
  opens a plugin screen or invokes the method on that workspace's node.
  The buttons withdraw while a changed catalog is being refreshed.
- The composer track bar shows direct-action plugin pills registered for
  that agent and workspace. Pressing one uses the same catalog checks
  and sends the agent context with the method call.
- Admin callers can open supported settings screens from the plugin
  row menu on their selected host. Method-backed controls use the
  existing plugin dispatch. A screen with one bound select reads and saves
  on its original connection. Reload reads the current revision after a
  conflict or an uncertain save.

`kit::screen_header::frame` is the shared screen/back-header renderer:
`Content { title, leading, actions }` and typed desktop/compact density.
The ordinary header and compact callback entry points delegate to it.
Navigation controls/actions are already wired by the caller; the kit owns
no route, sidebar state, titlebar or window drag. Desktop title is 14/300;
compact is one-line 16/500 with a 44-point menu button. Chrome integration
and avoiding duplicate sidebar toggles stay with the desktop lead.

The settings page accepts one optional `page::DetailHeader` (title and
caller-owned back callback). Ordinary page calls pass None; detail headers
use the same shared `kit::screen_header` frame as other areas. The existing
`compact_header` wrapper supplies its navigation callback to that renderer,
so ordinary and detail navigation keep one compact look.

Diagnostics uses `Glyph::Stethoscope`, one original24-grid/1.5-stroke vector,
consumed at16 for pointer and20 for compact settings navigation.
Settings' list also draws `Glyph::FolderGit` (Projects, Workspaces) and
`Glyph::Boxes` (Providers) and `Glyph::Blocks` (Plugins): original drawings
on the same grid after Paseo's `FolderGit2`, `Boxes` and `Blocks`, at the same
two sizes.

The source-specific `host_rename_button(id, ButtonState, tokens)` keeps
Paseo's pencil: `theme::icon::SM`, padding `spacing::S1`, `theme::radius::MD`,
static muted ink, a frame and a hit (slop `spacing::S2`) computed from those;
its caller owns the callback and pending state, with no extra paint. Unlike
Paseo's it has no accessible name (the kit has no accessibility tree yet).
Enabled actions consume the left-button release after the generated caller
click, without a capture handler. Later transparent sibling overlap remains
an open kit hit-test policy; this is parent isolation, not global occlusion.

### Theme cycling

Settings > Shortcuts > General lists **Cycle theme**. Its default is
Command+Option+T on Mac and Control+Alt+T elsewhere, through the same
registry used for rebinding and conflicts. It calls `Theme::next` and the
existing appearance preference setter. The command center suppresses this
action, including a rebound key; character-preferred input and focused
composition stand down before shortcut matching. Non-Mac terminal focus is
excluded by policy; the focus query covers the terminal session's screen and
every terminal tab (`Shell::terminal_focused`).

### Named colour palettes (ADR 0070, staged)

The kit can build `theme::Palette::{Light, Dark, Zinc, Midnight, Claude,
Ghostty, PureBlack}` through `Tokens::palette`. `Scheme` still means only
light or dark: status and syntax retain their existing scheme-specific
sets. `Tokens::of(Scheme)` and both shipped token constructor bodies are
unchanged. The new dark variants share one tint-to-token mapping; their
authored values and deliberate brand-accent substitution are in ADR 0070.

The existing stored `view::prefs::Theme` now includes all seven concrete
palettes and System. Appearance keeps its existing tiles, with System
first. One app adapter supplies both their previews and the applied tokens;
it compares actual tokens so two dark palettes do not collapse to Dark.
`set_palette` updates the component layer and refreshes the windows too.
The run override still pins light/dark as before. The plan and current
verification limits are in `docs/plans/app-themes.md` at the repository root.

`theme::palette::GREEN_500` remains the fixed success colour used by the
typed menu. It has one definition, shared with the named palette module;
it is not replaced by the theme's accent or semantic status signal.

### Rules every screen follows

`kit::theme::spacing` contains Paseo's complete spacing scale, with its
keys in the constant names (`S0_5`, `S1`, …) and values in logical points.
Its exact-value test keeps every step comparable with `styles/theme.ts`.

- Words through `view/locales/` (or an active area's remaining `view/src/text/` table); English and Korean together.
- Colours, type, spacing and radii from the kit's tokens, never a literal
  in a screen. Pretendard is behind every face (the kit sets it); no
  generic family anywhere. `node scripts/check-tokens.mjs` holds the part a
  tool can see: a `px(<number>)` in `app/src` (one equal to a spacing step
  is written `px(spacing::S…)`), and a hex colour anywhere outside the
  kit's tokens (`kit/src/theme.rs`, `kit/src/theme/`). What was there on
  2026-11-14 is listed per file in `scripts/tokens-allow.txt` and may only
  fall (`px-step` 443, `px-other` 90, `hex` 44).
- An error belongs beside the control it is about; the frame's foot is
  for what belongs to no control.
- Every screen works from 360 points wide (the phone); targets are 44
  points on touch; nothing depends on hover (ADR 0036).
- One compact width, as Paseo's (below its `md`, 600,
  `constants/layout.ts`): `kit::breakpoint::PHONE`, which
  `kit::picker::COMPACT` is and the layout's Compact
  (`view::layout::COMPACT_LAYOUT_WIDTH`) equals (the app checks it when
  it compiles). Below it the sidebar is a sheet from the title bar's menu
  button and the title bar's statuses are icons; controls are
  touch-sized (44); dialogs, pickers and titled menus are sheets from the
  bottom; the workspace has one compact header. From 600 up the window is
  a desktop's: centred dialogs, popovers, pointer-sized controls, as in
  Paseo (TRACKER 798, the coordinator's ruling; before it the phone form
  ran to 768 while the layout changed at 600). The browser build's own
  page still folds its sidebar at 768.
  `kit::breakpoint::INSPECTOR` (1280) folds the inspector, when there is
  one.
- No library's default look anywhere (the owner, on 0.0.0.0.3): fields
  are the kit's (`TextField`: a form field, or the composer's bare text
  in `composer_card`), pickers the kit's (`pill` and `combobox`),
  buttons the kit's; carets and marks are the kit's vector glyphs
  (`assets::Glyph`), never characters. Controls take their colours from
  `tokens.neutral` (Paseo's scale); the accent is the brand's.
- A struct pattern over a protocol type (`vessel_proto`) ends with `..`,
  so a field a newer node adds does not break the app (old and new peers
  are both accepted). The exception is a type that carries what a person
  approves or agrees to (`ProjectCommands::Listed` in `Listed::of` and
  the worktree's `NeedsApproval` that carries it; the permission card's
  `PermissionRequest` and each `PermissionOption`; an `InstallOffer`
  where it is shown and run): its pattern names every field on purpose,
  with a comment saying so, so that a new field breaks the build until
  the screen shows it or refuses it by type. Ignoring it would let a
  person approve something the screen never showed.
- The sidebar and the conversation's timeline are drawn as regions
  (`app/src/region.rs`): GPUI views of their own, cached between frames,
  drawn again whenever the shell changes. A field's caret blink (or any
  view's own notify) outside a region then draws the window without it.
  What a region shows must come from the shell or from views drawn
  inside it: a model entity read there and notified on its own would
  leave the region showing old content. Measured on 2026-11-14 (release,
  composer focused on an open session, the caret blinking): the app's
  own work per blink fell from 7.1 to 2.1 ms (the draw probe below).
  A region is drawn again when its size changes, but layout comes after
  drawing: a decision taken from a size measured at the last layout (a
  list's viewport width) is a frame late, and with nothing else marking
  the region it stays late. Such a decision checks itself with a canvas
  that measures this frame and marks the region dirty only when the
  answer changes (`conversation::outline::width_probe`, the chat outline
  rail that stayed at 800 x 600 in 0.0.0.0.19).

### The brand's drawing (ADR 0059)

`view::brand` decides the mark's large multiline drawing without a toolkit:
the measured ratios (`ratios`), offset lines with concentric turns, loops
and the star (`geometry`), where each screen's drawing goes and how it
steps down as the window narrows (`layout`), the first message's journey
(`motion`: 300 ms move, 150 ms star to circle, 150 ms the agent's mark, the
kit's motion tokens and curve), and the shapes the kit paints. Its
tests place the drawing over the real screens' measured boxes (1280, 1920
and 390 wide) and check it never comes within 12 points of text.

`kit::vector` paints shapes it is given (points with a stroke or a fill,
a share of one theme ink) as the agent marks are painted: rasterised at
exactly the device pixels they cover and drawn 1:1, cached by content
(twelve rasters, at most two of them panel-sized; one pushed out is
dropped from GPUI's atlas). `vector::drawing` makes its shapes at paint
time, so a backdrop can use boxes the content measured in the same frame,
and rasterises only the area it fills (the open session's frame runs far
below the screen); `vector::inline` draws in a box of its own (the
avatar).

`app::brand` is the shell's `brand`: the new session's column gives
`on_children_prepainted(shell.brand.new_session(skip))` (the heading, the
composer's card and the pickers after `skip` children; any later child,
such as the "no machine yet" note, counts with the pickers), the session's
screen gives `shell.brand.session_body(viewport)` and its composer's column
`shell.brand.session_column()`, the row waiting for the reply gives
`shell.brand.reply_head()` (its first child is the avatar's slot, where the
star lands), `shell.brand.sent()` starts the journey, and `brand::avatar(…)`
draws an agent message's avatar. The
journey steps once per presented frame while it runs; held motion (reduced,
off, a software renderer) shows its end at once.

`kit::window_glyph` draws the title bar's minimise, maximise, restore and
close glyphs in the mark's line language (one line, round ends, corners on
half a pitch, the back stroke broken one gap short of the front one) at 9
points, in whole device pixels at every scale: the line `⌊scale + ¼⌋`
pixels (1, 1, 1, 2), the gap at least two, straight strokes on whole rows
through `vector::snapped`. The cells, their fills and their hit areas stay
the chrome's. `kit::frame::panel_edges` draws the content panel's edge as
two lines one pitch apart (one at a phone's width) with GPUI quads whose
boxes and widths are whole device pixels; it sits in a parent that does not
clip and replaces the panel's own border. `kit/examples/window_glyphs.rs`
is the audit sheet: every glyph in the bar's four states and the two-line
edge, captured at 1, 1.25, 1.5 and 2 (`GPUI_X11_SCALE_FACTOR`).

## Why GPUI, and which

ADR 0035: the app is native, drawn as Zed draws its own; Zed's framework
is a reference and is not taken as it is. The kit is ours so the layer
under it can change. Underneath for now: the `gpui-pre` snapshot 0.3.10
(Zed's tree, republished weekly), with `gpui-component` 0.8.1, the newest
pair the community mobile layer also pins. Every problem met with it is
in `docs/plans/backend-m12-spike.md` (question 9). The toolchain is Rust
1.98.1 (`rust-toolchain.toml`), not Vessel's 1.93: the snapshot uses
`std::hint::cold_path`, stable since 1.95.

## Build, run, gate

```bash
cd spikes/native
(cd ../../web && npm ci)          # Pretendard comes from the page's packages
scripts/fonts.sh                  # the faces into assets/fonts (not committed)
cargo run -p vessel-app
```

When the kit's list of faces grows, run `scripts/fonts.sh` again in every
worktree: the build embeds each listed file and fails on a missing one
(2026-11-15: Geist Mono's bold, italic and bold italic, for the
terminal's SGR 1 and 3; CI runs the script on every gate).

Terminal history reads carry a process-local opening identity through the
link, including refused commands. Reopening the same machine/session cannot
take an earlier read or replay completion. Live bytes also replay on the
background executor, so a burst of small records never resets a UI parsing
budget. The retained frame includes appearance, measured metrics and viewport;
a quiet terminal follows theme/code-size changes even with motion held.
Wheel and recognized touch pans expose view's bounded history. Cursor work
stops on blur, navigation, hidden presentation and held motion.

Linux's ignored `terminal_states_capture` test draws the real shell against
a disposable fleet with `VESSEL_CONFIG_DIR`, `VESSEL_TEST_TERMINAL_SESSION`
and `VESSEL_TEST_TERMINAL_STATE=ready|loading|unread`. Ready reads normally;
Loading holds a receipt and Unread passes a typed failure while the real
follow continues. These two fixtures prove display states, not transport
failure. They cannot be enabled in an installed build. Use a private display
and the fake-fleet procedure below, and inspect each resulting image.

A `.cargo/config.toml` beside this file (untracked, one per worktree)
sends build output to a directory of your own on the data disk with six
jobs; one build at a time.

Linux needs the X11 and Wayland development libraries GPUI links
(`libxkbcommon-dev`, `libwayland-dev`, `libxcb*-dev`, `libfontconfig-dev`)
and ALSA's (`libasound2-dev`, for cpal's notification tones, ADR 0114);
to run, a Vulkan driver (Mesa's is enough) and `libasound.so.2`
(`libasound2`).

The gate of this workspace (the main workspace's lints are copied into
its manifest), run from `spikes/native` with its pinned toolchain
(`rust-toolchain.toml`), the whole workspace, never a `-p` subset; every
track runs exactly this before it reports a slice:

```bash
cd spikes/native
cargo fmt --all --check
node ../../scripts/check-rust-size.mjs --workspace .     # file budget
node ../../scripts/check-boundaries.mjs --workspace .    # this README's crate tables
node scripts/check-tokens.mjs                            # tokens, not literals
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

The three `node` checks build nothing and take about a second, so a
violation fails before the compile. The file budget is the main
workspace's (`docs/QUALITY.md`, M3): a file of product code over 500 lines
fails unless `scripts/rust-size-allow.txt` lists it, and a listed file may
not grow past its recorded size (22 files on 2026-11-14). The release
workspace (`spikes/release`, whose crates the app links) has the same two
checks in its own gate (`spikes/release/README.md`).

Environment:

- `VESSEL_CONFIG_DIR`: another configuration directory (its
  `vessel/nodes.toml` is the book; `vessel/app-prefs.json` the app's
  remembered choices), as the CLI reads it.
- `VESSEL_APP_LANG=ko|en`: the language (default: the system's).
- `VESSEL_APP_THEME=light|dark`: the scheme (default: the system's).
- `VESSEL_APP_SIZE=1280x800`: the window's size.
- `VESSEL_APP_TITLEBAR=system`: the system's title bar and frame instead
  of the app's own (the way out if the app's bar misbehaves on a
  platform).
- `VESSEL_APP_NO_UPDATE` (any value): no updates for this run.
- `VESSEL_APP_CONVERSATION=full`: conversations as the "Full" display
  setting shows them (every tool call a row of its own; an agent's log
  as one folded row) instead of collapsing tool calls, until the app
  reads that setting.
- `VESSEL_APP_SLOW_MOTION=<n>`: the brand's first-message journey runs
  n times slower, so a capture on a virtual display can take its frames
  (with `VESSEL_APP_REDUCE_MOTION=0`). Nothing is stored.
- `VESSEL_APP_SCROLL_BENCH=<entries>`: once the session shown holds that
  many entries, it scrolls itself for 600 frames and logs the median,
  p95 and longest frame.
- `VESSEL_APP_FRAME_LOG=<file>`: a line per frame a moving control draws
  and, for every window frame, `draw <time> <took>`: the microseconds
  from the root's render to the end of its paint, the app's own CPU per
  frame before the renderer rasterises (on a software renderer the
  process's CPU is mostly rasterising and grows with the pixels).
- `VESSEL_BUILD_LABEL` (at build time): the label in the title bar and
  the sidebar's foot, `dev` without it. With `VESSEL_UPDATE_KEY` too and
  the feed's address written into the built executable afterwards (track
  R's `build.sh` does both; ADR 0099), the build updates itself; without
  them it never does.

## Composed sections in one bounded viewport

`kit::ScrollViewport` is the shared scrolling body for already rendered
sections. Keep its `ScrollState` across renders and add sections in order;
they retain natural heights while the viewport fills only available flex
space with a zero minimum height. Keep fixed header/footer siblings outside
it. `SectionIndex` queries measured section bounds before the body's own
scroll offset; `bounds` and `offset` report the viewport and current position.
The state also supplies a minimal focus/reveal wrapper for an existing focus
target. It provides no button activation or complete row accessibility.
Wheel handling and clamping remain GPUI's, with no new scrolling physics.
`VirtualList` remains for indexed, virtualized row delegates. Existing dialog
and autocomplete internals are not migrated by this control-only change.

## Trying it against fake nodes, and capturing a screen

```bash
# in the repository root: the node, the CLI and the fakes
cargo build -p vessel-cli -p vessel-node -p vessel-testkit --bins
# here: two nodes with fake agents and a book naming them
scripts/fleet.sh start /tmp/fleet <the main workspace's target>/debug
(umask 077; VESSEL_CONFIG_DIR=/tmp/fleet/config cargo run -p vessel-app)
/tmp/fleet/pair.sh                # a pairing link for `laptop`
scripts/fleet.sh stop /tmp/fleet
```

The fake agent answers `plain` with an echo, `entries <n>` with `n`
entries, `wait` by waiting, `shapes` with a real conversation's shapes;
any other prompt runs a tool that asks for permission. The fleet's
Claude Code adapter offers what the real one sends
(`FAKE_ACP_OPTIONS=real`, `crates/vessel-testkit/src/bin/fake_acp/real.rs`):
sixteen models, subagents (`ocx-*`) with descriptions of several lines,
names longer than a list and Korean ones, an on/off option with no name.
Look at every picker with it before a build; `kit::picker`'s test lays
out rows of those shapes and fails if one grows past a line or runs into
the next.

Settings also has checked shapes (`scripts/settings-fixtures.py`): many
paired devices, long and Korean names, a never-seen and a revoked device;
a home bundle with instructions, skills and MCP names; a synthetic member
behind version zero with kept edits. These fixture reports do not run a
real member sync loop. The second machine has no paired devices. Sync
shapes include a current long-name member, a Korean unreported member, an executable skill and
present/missing/local-only secret names. `settings-fixtures.py empty ROOT`
makes the disposable second node an instructions-only home (no servers);
`settings-fixtures.py files-empty ROOT` makes it a server-only home (no files).
Both provide empty member and secret lists. The server-only shape names an
empty skills directory; a home naming neither an instructions file nor a
skills directory is refused. That shape exercises an unavailable publication;
`standalone ROOT` returns it to the default no-home shape.

Normal-build captures always mask the invitation. Revealed-state model
checks use inert, test-only invitations in `view/src/tests/devices.rs`;
no app feature can substitute a fake invitation in an installable build.

Screens are checked against the two `shapes` sessions the fleet makes on
`laptop`: a long thought streamed a few characters at a time (Korean
first, a syllable alone in a chunk), Markdown with a table, a 240-character code
line and Korean, a long path, a wide diff, a command on one long line
asking for permission with four answers, and 2,400 lines of output.
`shapes` has its permission answered (the output in the timeline),
`shapes-asking` is left asking. Every Claude Code session also opens
with the start-up log the real adapter writes before the first prompt
(ten `[session/create] …` lines, `FAKE_ACP_STARTUP_LOG`). `fleet.sh start`
fails if either `shapes` session lacks any of it (it reads them back
with `vessel log`), so a fake-acp built before these existed is caught:
rebuild it. A third session on `laptop`, `turns`, holds five turns (one
long prompt, one Korean; each tool's permission allowed): the outline of
prompts and read marks are checked against it. A fourth, `queued`,
runs a turn that waits until stopped (`wait`, which takes a steer) with
three prompts queued behind it (one long, one Korean, one short),
checked through `vessel session queue`: the queue above the composer is
checked against it. Two more, `ask questions` and `ask one`, are left
waiting on what Claude's adapter sends for its `AskUserQuestion` (three
questions, one choosing several and one in Korean, and one question):
the question card is checked against them. Three more, `permit plan`,
`permit codex` and `permit two`, are left waiting on permission requests
in the real adapters' shapes (Claude Code leaving plan mode with five
"always" answers, Codex's five answers, two at once): the permission card
is checked against them and the `shapes-asking` session's long command.

`scripts/shell-fixtures.py` adds eight long English/Korean session titles
(typed with `vessel run --title`, 121 to 150 characters: past an older
node's 120 and within protocol 30's 200, since a prompt's own title is cut
at 60; the fleet must speak protocol 30, base14.47 on) and long working
paths through the real CLI, pins two and archives two.
It reads the disposable node's durable projection to fail startup when
these shapes are missing. It refuses a book outside disposable loopback
endpoints or an adapter that is not the real-shape fake. This tests shell
layout against node data rather than hand-built screen rows.

The fleet also checks Agents and Models shapes (`scripts/agent-fixtures.sh`):
an added agent with a long name and argument, a definition whose program
is missing, Codex signed out, a failed status check, agent-supplied sign-in
steps, a missing Codex adapter on `build-server`, and a long model route.
Each node has its own fake program directory. Its `npm`, `npx` and `uvx`
never download or execute packages. To hold an app-started install for a
capture, create a FIFO at `<fleet>/<machine>-home/install-gate` before
pressing Install. Write `fail` to it to release exit 7, or `success` for
success. The fake installer prints its output but changes no installation.
The fleet uses private scratch directories (`umask 077`); run it as the
same development account that runs the app. Opening the registry allows
the node’s ordinary public catalogue fetch; all other fixture traffic is
local. The current SDK cannot exercise older/newer-agent readiness over
the wire; see `docs/plans/backend-m12-agents.md` for the source boundary.

On a machine without a display, use an Xvfb of your own on a free display
number (`ls /tmp/.X11-unix`), a fresh private authority file, Mesa's software
Vulkan, and ImageMagick's `import`. Run the app and fixture CLI as the same
development account, with the **same HOME and config root**: stored device
credential paths are relative to that home. A different app HOME can make a
correctly paired fixture appear unreachable.

```bash
umask 077
fleet_root=/tmp/work/vessel-fleet
capture_root=$(mktemp -d /tmp/work/vessel-capture.XXXXXX)
export DISPLAY=:140 XAUTHORITY="$capture_root/authority" # choose a free display
python3 - "$XAUTHORITY" "$DISPLAY" <<'PYAUTH'
import pathlib, secrets, subprocess, sys
path = pathlib.Path(sys.argv[1])
path.touch(mode=0o600)
subprocess.run(["xauth", "-f", str(path)],
               input=f"add {sys.argv[2]} . {secrets.token_hex(16)}\n",
               text=True, check=True, stdout=subprocess.DEVNULL)
PYAUTH
Xvfb "$DISPLAY" -screen 0 2880x1800x24 -auth "$XAUTHORITY" -nolisten tcp &
xvfb_pid=$!
HOME="$fleet_root" VESSEL_CONFIG_DIR="$fleet_root/config" \
  VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json \
  VESSEL_APP_THEME=light VESSEL_APP_SIZE=390x844 <target>/debug/vessel-app &
app_pid=$!
# Wait for the intended screen to appear before taking its capture.
# Drive the normal app with xdotool; use --window coordinates after mapping.
import -window <app-window-id> "$capture_root/shot.png"
```

Record the app source/binary hashes, PIDs, viewport, theme, language and UI
scale beside captures. Inspect every image: a mapped window or a successful
capture command does not prove navigation reached the intended screen.
For extra glyph scales set `GPUI_X11_SCALE_FACTOR` to 1.25, 1.5 or 2 at app
startup; the physical window grows with that scale. Before stopping an owned
process by PID, verify its executable under `/proc/<pid>/exe`. Stop your app,
fake fleet and display when finished; keep the authority cookie private.

## Translation files (ADR 0039)

`view::localization` sits beside the legacy tables. Its host build script
reads `view/locales/<tag>/<area>.ftl`, validates the Fluent AST, and generates
a typed API from English. The target library embeds the resources and does
no I/O. Prepare `Translator::get(locale)` before drawing: plain accessors
borrow retained fields, while messages with values are formatted when those
values change. The allocation-counting test covers warmed plain access.

`LANGUAGES` exposes each embedded tag, own name and completeness; the
checking locale `en-XA` is excluded. `resolve_languages` applies the checking
override, a typed preference, or the host provider's preferred system tags in
order. Each tag tries exact then base; English is the final fallback after the
list is exhausted. `resolve_language` remains the single-tag adapter. The app
uses sys-locale's existing native/browser list at startup or preference events,
with no locale I/O during drawing. English/Korean are the shipped languages;
a partial candidate stays outside the shipped directory. The source API is
English and Korean must be complete with the same variables. Run the shared
validator/report:

```bash
scripts/locale-coverage.sh
```

`view/locales/<tag>/formats.ftl` owns number separators, primary/secondary
sizes, ten digit characters, month/weekday names, whole date/time patterns
and the h12/h24 choice. Missing contributed settings/patterns use English.
The build validates settings and emits static numeric rules automatically;
adding a folder needs no separate generator command or Rust edit. Messages
call standard `NUMBER`/`DATETIME` names. NUMBER remains numeric for plural
selectors; DATETIME accepts typed Gregorian dates/local clock readings and
a caller-resolved zone label. This small implementation is not complete
Intl: no other calendars, time-zone conversion, currency/percent formatting,
significant-digit rules or automatic numbering-system discovery. Typed
decimals are finite, within the u32 count magnitude, and at most nine decimal
places. Patterns currently receive minute precision. Dynamic formatting is
performed when data changes, before painting. ICU4X is not a dependency of
this formatting layer; ADR 0039 retains its rejected measured cost.

Pairing is the first complete migrated area: its two dialogs, name/link
errors and successful status use `view/locales/{en,ko}/pairing.ftl`. Other
owners keep their area tables until their own migration. The shared machine
file-fault sentence still belongs to its table, including when pairing shows it.
About's licence and bundled-software labels use `about.ftl`; inventory roles
map exhaustively to cached plain getters in `view/src/about/words.rs`.
The Fluent libraries have the Translations role; UUID has the Identifiers role.
About's inventory test covers normal external declarations in both the shared
manifest and each native member, including target-only and inline declarations.
Member-local names not in the shared manifest follow its entries alphabetically;
fonts follow crates. Build/development-only dependencies are not inventory rows.
The connected-machine section and trademark section still belong
to their existing areas and have not moved with the licence vocabulary.
Title-bar/update-card labels use `update.ftl`. `view::updates::PreparedUpdate`
formats their value messages once per updater state or language event; the
host retains the runtime and typed state together in `app/src/update_words.rs`.
Renderers share the prepared text without formatting a version or progress
sentence. Developer build names remain data; numbered release prefixes and
whole status sentences live in the files. Typed updater errors select complete
recovery messages; their diagnostics stay in the state/logs. A failed restart's
owned frame notice also rewords on a language change without replacing a later
notice from another area. No update error's Display becomes UI text.
Rewind's menu and copy vocabulary use `rewind.ftl`; typed node error codes
choose safe whole recovery sentences. Its retained notice is prepared at
answer/language events. Conversation paints receive the shell's already-prepared
catalog beside their remaining legacy words; rewind diagnostics remain in logs.
Fork menus, empty-fork labels and source captions use `fork.ftl`. Source titles
are prepared at fleet/act or language events and evicted when no longer listed;
rendering borrows these cached captions. Failure/origin notices are retained at
the answer boundary for live retranslation. Typed fork/origin-read failures and
unknown empty-fork reasons choose whole recovery sentences; original diagnostics
remain in logs/session state. An uncertain fork asks to check the session list
before retrying.
Settings Chat uses `chat.ftl` for its section title, display row and choices;
the typed adapter borrows prepared labels. A live language change rewords the
existing picker while preserving its selected preference. Content-width labels
remain in their Appearance area until that area moves.

Settings Diagnostics controls use `diagnostics.ftl`. Its copied notice rewords
on a language change while the collected report and clipboard data stay fixed.
The technical report keeps its stable English schema and existing redaction,
as in the reference; collecting/refreshing remains an explicit action.
General's Language row uses System first, then each embedded language's own
name. Its typed preference goes through `Prefs::prefer`; labels, retained
field placeholders and pairing outcomes update at once, without restarting
or clearing typed input. `VESSEL_APP_LANG` wins over that preference.

For a normal app run against your private fake fleet, use
`VESSEL_APP_LANG=en-XA` to check expanded pseudo-language strings; the
pseudo-language is never offered as a saved choice. Unset that override
when checking the General row's live language change.

Add a string to `en/<area>.ftl` and `ko/<area>.ftl`, with context comments
and the same variables, then use the generated accessor in its caller.
A whole sentence is one message; use selectors instead of joining pieces,
and mark short buttons/badges in the comments. Counts are numbers, never
formatted strings. Prepare plain strings before painting and format dynamic
messages only when their data changes. See [the translator guide](view/locales/README.md)
for exact steps, supported grammar/formatting, and the area migration recipe.


### Add a language

A folder under `view/locales/<tag>/` is embedded in the released app and
listed in the chooser by its own `meta-name`. It is not a draft area.
Before adding it, the coverage report must show `0 missing` and
`complete=true` for every language being shipped, with no syntax, variable
or formatting-rule errors; the complete native gate must pass. The staged
app currently ships only English and Korean while legacy tables remain.
A report over migrated messages does not prove those legacy screens are
translated.

Prepare a candidate outside `view/locales/`, alongside copies of the
current English/Korean source folders, and inspect it without shipping it:

```bash
scripts/locale-coverage.sh --root CANDIDATE_ROOT
```

The two-message Japanese folder is solely a test fixture under
`view/tests/fixtures/locales/`. Registry, coverage and fallback tests read
that root; its partial translations never enter the released registry.
To inspect that proof, from this workspace:

```bash
scripts/locale-coverage.sh --root view/tests/fixtures/locales
```

Without `--root`, the report also reads the compiled shipped-language list.
Core validation supports partial candidates and English fallback; the
released-catalog test requires every shipped catalog to be complete.

### Browser-only wording capture

The browser-unsupported pairing sentence has a Linux display-test harness:
it feeds that typed result to the actual pairing renderer after the normal
offer reader succeeds. It proves the sentence and layout, not that a browser
transport runs. It is compiled only into tests; the installed app has no
preview option or event override. The ordinary gate reports this explicit
display test as ignored.

On your private authenticated Xvfb, create a FIFO in a private capture
directory (`mkfifo -m 600 "$capture_root/offer.pipe"`). Pipe your private
fleet's `pair.sh` stdout directly into that FIFO from a background writer;
never print the link or keep it in a regular file. Set
`VESSEL_TEST_PAIR_LINK_FILE` to the FIFO and `VESSEL_CONFIG_DIR` to an
isolated empty capture config, then run from this workspace:

```bash
VESSEL_APP_NO_UPDATE=1 VESSEL_APP_LANG=ko VESSEL_APP_THEME=dark \
  VESSEL_APP_SIZE=390x844 cargo test -- --ignored --exact \
  pairing_browser_words_capture --test-threads=1
```

Dismiss the pairing dialog with Escape, then close the window to finish the
test. Remove the FIFO and stop your verified owned writer/display/fleet
processes by their PIDs. Connection,
storage and name-error captures use the normal app and real isolated failure
paths, without this harness.

## A release

`spikes/release/build.sh` (the release track's) builds every artifact of
a label from this workspace, signs the set and replaces it in the
distribution directory at once. Nothing here writes there.

Git's screen policy models live beside its request preparation in
`view::workspace::git`: the compact Changes head, checked branch choices,
commit scope and submit gates, keyed pending intentions and file actions bound
to the code panel's shown machine/root and comparison. Retained draft facts
preserve the form after a failed refresh; only a ready read authorizes a write.
Drawing belongs to `app` through the kit, and prepared node calls belong in
`link`; Git output is never interpreted in a drawing callback.

Git's commit scope count, path preview and submit share one eligibility rule;
a partial zero remains unknown. Failed and unread facts give retry/read guidance,
and only a pending read says it is refreshing. Keyed success receipts retain the
original stash intention and protect the one-second success reset from late timers.

`Type::MonoBody` is the form path's 14/20 normal code step (GOAT's commit
summary). Existing `Mono` remains 12/20. Both use the independent code scale and
same embedded face/fallbacks; ordinary type continues to use the UI scale.

### Official agent artwork (ADR 0048)

`kit::agent_mark` is the one embedded-image control. Its opaque `Artwork`
constants carry reviewed vendor vectors, `Size` the requested logical
size, and `Space` the surface's existing room. Unlike `glyph`, it preserves
colours. A brand minimum/clear space that does not fit produces the bot
fallback. No URL or SVG from the wire reaches this control. Source hashes,
terms and permission requirements are in `docs/design/agent-marks/README.md`.

`agent_mark::GITHUB` is shared artwork for Copilot identification and
GitHub forge pages. `forge_mark(Forge::GitHub, size, tokens)` supplies the
second typed use without a second copy. An agent mark's identity still
belongs to `view`; the kit knows no node or session. The Invertocat's agent
use requires explicit GitHub Copilot wording in the same row or tooltip
(ADR 0048). Every mark, Gemini's gradient spark included, is a vector
rasterised at the device pixels it lands on (`agent_mark/raster.rs`);
none goes through GPUI's `img()`, which stretched a once-rasterised
texture and broke the marks at 1.25 and 1.5. The sharpness sheet
`kit/examples/mark_sharpness.rs` is the check.

The artwork picker header requests 16-point ink and reserves the official
image viewport width, rather than its rows' common 32-point column. A long header title follows the reference's
single-line ellipsis. Disabled artwork retains its approved colour/opacity;
the words and controls are muted separately. Enter validates the current
row's availability and bounds before dispatch. The 44-point touch model
pill holds OpenCode's 32 × 36 clear-space box; the short pointer pill and
inline spots use Generic. A Settings ProviderRow needs a fitted adapter,
not an unconstrained 36-high child inside its padded content band.

`view::AgentMark::of` maps only typed node identities; `app::agent_mark`
adapts them to kit artwork once. The draft, sidebar and board call that
adapter. Added agents retain Generic even if their labels mention a brand.
Settings › About lists vendor sources, trademark terms and the Gemini
spark's separate software licence. For long-name capture fixtures,
after `scripts/fleet.sh start ROOT TARGET`, run
`bash scripts/mark-fixtures.sh ROOT TARGET`; it checks the node's saved
bilingual titles and full custom-agent labels before captures.

### Open in editor and reveal (TRACKER 467, ADR 0123)

For a machine whose node runs on this computer (`Event::ThisComputer`),
the session header has Paseo's split button before the code panel's
toggle: the preferred target's icon opens the session's folder, or the file
the Files tab shows at the line it was opened at, and its caret lists
"Choose editor" with a check on the preferred target (choosing one only
keeps it, per project, in `preferred_editors`). The Files menu adds "Open
in <editor>" on folders and "Reveal in <file manager>" on every entry, and
the sidebar session menu "Open in file manager". The rules are
`view::open_targets` (Paseo's 25 targets, their commands, install paths
and arguments, the listing and a path guard: canonical, existing, under
the session's folder); the app lists and starts off the UI thread through
one seam (`app/src/areas/workspace/open_targets/launcher.rs`), whose test
form only records. Editor marks are `agent_mark::CURSOR`, `VSCODE`, `ZED`,
`ANDROID_STUDIO`, `XCODE` and `WEBSTORM` (sources and terms in
`docs/design/editor-marks/README.md`); a list draws them with
`picker::Leading::Artwork` in the glyphs' 16 column.

Machine management uses `view::machine_book` for validated names, edit outcomes
and safe localized failures, and `link::machines` for the CLI's existing node
book. `BookFile` is reopened immediately before each atomic edit; the app does
not maintain a second machine list on disk. A forget ends the app's watched
stream only, leaving the remote session running. Original file errors remain
at the file boundary because a malformed book can contain credentials.

The actor resolves the book path once and reads it on the blocking pool for
startup, tick, reload, retry and edits. Syntax failures share `FileFault` with
pairing; no transient raw parser error reaches an event. Failed edits leave
clients and the session follow untouched. Browser refusals retain the original
Read/Edited response shape. Actor regressions use real framed RPC clients on
bounded in-process streams, including client-preserving rename and watched
forget; no real agent or network endpoint is contacted. Other areas' aliases
and project follows must be integrated before the Machines screen is delivered.

Branch choices distinguish local identity from a remote-tracking ref even when
their printable names match. Only the current local branch is a no-op; remote
choices always pass the existing remote-prefix and local-name validation.

The git toolbar (`app/src/areas/git/`) sits in track F's Changes-tab slot
and follows the repository F shows (`Shell::code_git_context`, read only).
It uses the workspace channel the code panel already has: a read is taken
when its echoed root is the one followed and a read of it is out; a write
when it equals the one write in flight. What choosing an action does is
`view::workspace::git::step` (explain in an Info toast and send nothing,
open a form, or send one prepared write). Its shapes on a running fleet:
`bash scripts/git-fixtures.sh ROOT TARGET` adds one project and session
per state (commit on a feature branch and on the default branch, push,
pull, no upstream, in step, push refused by the remote, no commits,
detached), bare remotes under `ROOT/remotes` with `main` as `origin/HEAD`, and a
device paired as a person pairs one in `ROOT/person-config`; the fleet's
`ROOT/readonly-config` shows what a read-only device sees. Run the app
with `HOME=ROOT` for either book: they name their credentials from it.
A branch name is drawn on one line cut in its middle, never wrapped
(`app/src/areas/git/name.rs`).

A session's pull request (`app/src/areas/pulls/`, rules in
`view::workspace::pull`) is read from its card (`CardDetail.pull_request`,
the node's watcher keeps it fresh) and asked on the same workspace channel
(`Ask::Pull`: `pr.get`, `pr.open`, and the pane's `pr.timeline` and
`pr.check`, ADR 0088). The git menu offers Create PR or View PR after the
remote actions (Paseo's `git/policy.ts`); Create PR opens a form with
`gh pr create --fill`'s defaults, as the node takes no title from a model.
The pull request's pane is the code panel's Pull request tab, listed after
Changes and Files while the card names one (`workspace/code/pull_tab.rs`;
the link at the head of the Changes tab opens it): Paseo's toolbar, header,
every check grouped with its ring and times, and the activity's cards
(`areas/pulls/pane*.rs`), with Add to chat into the session's composer and
each card's menu (Add to chat, Copy, Open on GitHub; `pane_menu.rs`, rows
from `view::workspace::pull::card_menu`). Every control is named for
assistive technology; folds say whether they are open.
A card shows its number, state and checks under the branch; its hover
card's checks row (TRACKER 810, 824) leads with the forge's mark and counts
each state from the summary's tally (`view::sidebar::hover`), and the
row's checks glyph (TRACKER 426) is Paseo's ring: a check, a cross, or a
pie filled by quarters from the same tally (`CardPull::quarters`); the
row is named as Paseo's (its title, machine where shown, "Pull request #N",
status unless done; `SidebarWords::row_name`). The fleet's
nodes reach no forge (the remotes are bare repositories), so the screens
there show why a pull request cannot be opened.

The Files tab orders its tree as Paseo's explorer does (Name, Modified,
Size, the trigger at the end of the Files bar moving to the next), kept as
the page's preference `layout.explorer_sort`. Name needs only `file.list`;
Modified and Size inspect each listed folder (`file.inspect`) and keep the
facts by path until the root changes (`app/src/areas/workspace/code/sort.rs`,
order in `view::workspace::file_tree`). A machine below the file panels'
protocol sorts by name and shows no trigger.

A file opens in Paseo's built-in panel for its name (F-F38, F-F40;
`view::workspace::viewers`, `app/src/areas/workspace/code/panels.rs`).
If the native Source editor's first read fails, Retry reads that same
workspace file again without closing its viewer.
Markdown has the Preview|Source control in its head and opens on Preview
unless it was opened at a line. The Preview draws the edit's text through
the kit's Markdown. A relative link opens that file in the Files tab, a
web link opens in the browser, and an image under the root is read with
`file.read_bytes`. Past Paseo's native display budget (10 MiB), or when
read only in part, the Preview says "This file is too large to display".
Its document (front matter and body) is derived once per text, known by the
edit's revision or as the read shown, not on every render.
On a machine with the file panels' protocol, an image (png, jpg, gif, webp,
svg) is read whole into memory (`link::workspace::image_bytes`, checked
against the version's hash). It is drawn fitted to the panel and zoomed as
the lightbox zooms (`view::composer::viewer` with `Fit::Panel`), and read
again when the watch sees the file change. HTML stays Source only: the app
has no web engine (coordinator's ruling 2 of 2026-11-19, until ADR 0020).
A Markdown file's front matter (`---` YAML at the top) is the page's
two-column table above the body, read by yaml-rust2 0.13.0 as Paseo reads
it (`view::workspace::front_matter`, its cases with the page's tests). The
crate came in through the fixed native-crate-lock step; it adds hashlink
0.12.2 to the lock, its default `encoding` feature stays off, and only that
module names it. Its events are pulled one at a time and counted first:
past 100 aliases, 10,000 expanded nodes or 64 expanded levels the block stays in
the body, because the loader, the emitter and a value's drop recurse per
level on the UI thread.

The kit's tokens reach the component layer's Base theme and its text views'
defaults (`kit/src/field/styles.rs::apply_tokens` sets the mode and calls
`Theme::sync_base`), so Markdown is drawn in the palette shown even when it
differs from the appearance the app started under (TRACKER 825).

Add project is Paseo's sheet (TRACKER 234, docs/plans/wp-add-project-flow.md):
the sidebar's "+", the composer's "Add project" row and Settings > Projects
open it over the window (`kit::flow_sheet`, Paseo's panel); its pages are
the machine (when more than one is online), the methods in Paseo's order
(Search for directory, Browse, Clone from GitHub, New directory), a
directory search, a repository typed as a URL or
`owner/repo` and its destination, and a new directory's parent and name
(`project.create_directory`, ADR 0113). The pages' behaviour is
`view::workspace::add_flow` (the page's model, same cases); the sheet asks
and draws (`app/src/areas/workspace/add_flow.rs`). On a search page the
field asks `folder.suggest` (ADR 0112) 250 ms after the last key, and the
answer counts only for the machine and text it was asked for; a success
opens a new chat in the project, a clone Settings > Projects with its
progress. A machine below protocol 34 gets no `~` paths and New directory
says to update it. Browse (TRACKER 816) is offered on a machine whose node
reports this computer's hostname and OS (`view::this_computer`, decided by
the link per fleet read and sent as `Event::ThisComputer`); it opens the
system folder chooser (`prompt_for_paths`, one folder, folders can be
created there) and adds the folder from the methods page
(`app/src/areas/workspace/add_flow/browse.rs`). Projects show
their own icon (`project.icon`, asked once per project when a machine's
list first names it), else Paseo's lettered identity square (its ten
fills keyed by the project's id, `kit::theme::identity::Hue::of_key`, as
the page keys them), 16 square and 20 at a phone's width, in the sidebar
and in Settings > Projects (`app/src/areas/workspace/project_icons.rs`).
A machine below protocol 32 lists only its projects' roots and a typed
path, and draws the squares.
Icons and the Files tree's inspections are background file work: they
wait on one line per machine, two out at a time
(`app/src/areas/workspace/background.rs`), since the node serves file work
on four slots and refuses a fifth at once; a person's own file action keeps
a slot. A folder whose inspection was refused is asked again with the next
folder listed.

The fake fleet also checks N3's node timezone and schedule preview through
`wire-gaps-fixtures.py`: ten runs, an omitted zone using the CLI's zone (different from the node's),
and an impossible-expression refusal. No schedule is saved by this check.

The reviewed settings controls from G3's 263d4a5/70bcfd5 supply the section
trailing slot and shared custom-content frame. Integration keeps the
lead's code_row and hint-face delegation; its private row_faced delegates
to that same frame. G3's 64167097 supplies red_300 unchanged in both themes
for ProviderRow error detail; semantic danger/status signals stay put.

`agent_mark::settings_mark(art, Size::Sixteen, SettingsRowEdge, tokens)`
fits reviewed artwork inside the unchanged shared settings row frame.
Its 24/23-high first/following layout slot uses the existing padding for
OpenCode's 32 × 36 quiet box; the image's integer edges and name baselines
are checked against the previous Chevron 14/Bot 16 composition. Generic
keeps that setting row's foreground colour. The kit still imports no view.
The standalone mark audit accepts `VESSEL_MARK_SCENE=pills`, `settings`
or `settings-errors` for the real pill_parts and shared-frame fit fixtures.
The measured reference ink and per-brand boxes are in the artwork source
record. No restricted vendor original is bundled by those fixtures.

For an initial Agents-loading capture, a FIFO named `discovery-gate` in a
fake node's scratch home holds fake Codex's version probe until the node's
own five-second bound ends it. Remove the FIFO before ordinary probes.
The fleet checks this fixture in an isolated scratch home using `timeout`.

The disposable settings fixture also checks read-only and session-access
device rows. For an already-seeded fake fleet, `settings-fixtures.py
row-access <fixture-root>` updates only its named inert records; fresh
`fleet.sh` runs seed those scopes directly.

It also joins the build server to the Settings fixture's laptop home,
checks leave and standalone refusal, revokes that temporary identity, then
joins with a long member label and waits for the real apply/report. The
existing behind/conflict report remains a synthetic Settings fixture.
Only disposable harness homes receive files. A real Read-only pairing is
stored as `laptop` in the separate `ROOT/readonly-config` book (select it
with `VESSEL_CONFIG_DIR`); it can read local history, cannot see member
identities and is refused sync/leave. `node pair --read-only` creates that
credential through the same public invitation RPC; no credential or link is
written to the fixture report.

### Identity paint

`kit::theme::identity` owns generic identity hues, scheme-dependent ink and
stable translucent grounds after the reference identity-color table. Label,
project and host surfaces map their own domain values to `Hue`; the kit never
depends on protocol types. The named palette builder and brand accents remain
independent because identity colors identify a choice rather than a status.

Settings Overview keeps its page and book-edit commands in
`app/src/areas/settings/overview.rs`; `overview/dialogs.rs` only renders
rename/removal dialogs and delegates actions to that parent. The browser
demo's fixed agent and ACP-option catalog is `link/src/demo/catalog.rs`;
`demo.rs` retains session state and event generation. These boundaries do
not add another edit rule or another node implementation.

`cargo run -p vessel-app-kit --example host_rename_audit` opens an isolated
input audit of the shared rename action: ordinary, disabled, adjacent
button and clipped-parent cases. Counters distinguish the action, its
parent's mouse-down/release and the neighbour. It starts no node and adds no app
route. The fixed grid is an audit fixture; the action itself is unchanged.

`TextField::select_all` uses the existing engine for line and multiline
fields. Rename consumes the shared typed `Editability` at dispatch/answer;
its `rename_element` profile wraps the same bare editor. The kit-internal
`field::settings_frame` shares only the inset-focus bridge with Appearance
profiles, leaving chrome to each profile and all events in the one engine.

### Composer shell policy

`view::composer_shell` owns pure mode/access/fullscreen policy, ordered command sources, file-reference values and gesture projection (ADR0085). The current input wrappers retain one TextField Entity and delegate early client commands to the existing lifecycle. Attachments/mentions and the lightbox stay with their owner. Scoped resident construction/retention remains test-only until the sole registry cutover. Validation, unavailable contracts and supported source paths are recorded in `docs/plans/wp-composer-shell.md`; no complete package/UI pass is claimed.
### Attachment previews

Click an image in either the composer tray or a sent message to open the
window lightbox. Its toolbar zooms in/out, resets fit, and closes; a
ordinary wheel (also with modifiers) or a platform pinch zooms at the pointer, and dragging
pans within the image bounds. Escape, the close action, and a tap outside
the image dismiss it and restore the previous field's focus. Failed
image reads and decodes show a translated failure rather than staying in
a loading state. The overlay uses the shared surface transition, held
still by the existing reduced-motion setting.

The image viewport starts below the app's own title bar: the bar beside
the window controls is shaded (a press there dismisses, as Paseo's backdrop
does) and the controls' corner (`kit::chrome::controls_corner`) is left
uncovered, so minimise, maximise and close stay usable. The toolbar is the
kit's `ToolbarButton::viewport` cluster (ZoomIn, ZoomOut, Scan, X) at the
viewport's top right, shown while the pointer is over the viewport, after
Tab or a zoom key, and always in the compact layout
(`docs/plans/wp-b1.md`, "Lightbox toolbar correction").

An ended session resumes before its attachments upload; no text-only
prompt is sent first. The same upload, progress and retry tray is used
for new, running and resumed conversations. System file selection and
file-manager clipboard/drop delivery depend on the platform integration;
virtual-display captures cannot prove a desktop portal or URI-list paste.
Shared typed button content/loading/sizing is documented in
`docs/plans/backend-m12-g2-button-content.md`. Label/Icon/IconAndLabel share one
renderer; ButtonIcon::muted keeps the explicit source icon tone. button_control
adds guarded disabled/loading callbacks and Small28/px12 in both layouts with
Small20 ActivityIndicator. Medium is Pointer32/px16 or Touch44/px24; legacy
no-Window signatures remain Pointer. The published outline glyph API retains
its explicit tone and immediate-child geometry in the same shared renderer.

Action menus retain one published renderer (menu_right/TopRight, QUICK appear,
fill_in) and add typed leading14/16, Pending/Success, selectable Muted, KeepOpen,
measured open_end and caller width. See docs/plans/backend-m12-g2-menu-base4.md
for exact source, focus limits and consumer integration. The canonical palette
GREEN_500 and existing CircleCheck own success ink/art; no second palette.

The shared trigger adds ProviderRow (More14, visual32/r8/hit48, open/hover
surface2+foreground, pressed surface3 background only) through one frame.
trigger_presented takes typed Closed/Open with ButtonState. Existing entries
keep Schedule/Git defaults. trigger_visual_size/trigger_space derive the same
visual footprint; passive size has no identity, input, glyph or anchor.
See docs/plans/backend-m12-g2-trigger-profiles.md for source and pending proof.

Menu Content's typed Layer keeps Screen/priority1 as default and offers
AboveDialog/priority3 through the same renderer. Its transparent viewport
input boundary consumes only the nested menu's outside press, preserving
its host dialog; no second scrim or area popup is drawn. See
`docs/plans/backend-m12-g2-modal-menu.md` for source and pending proof.

### Adaptive caller-content popover

`kit::popover` is the shared control for arbitrary settings bodies: captured
start/end anchor points on desktop and the existing dialog/snap renderer on compact
layouts. `PopoverState::open` returns an opaque lease; `PopoverHandlers::admit`
must accept that opening before any close or ReturnFocus acknowledgment. The
control rechecks after admission, so retained old input cannot close a newer
surface. Domain context and body actions stay with feature owners.

`PopoverContent` uses validated Width, natural compact content capped at80%,
and optional existing CompactLayout. DialogLayout's typed BodySpacing::Caller
avoids adding a second inset around forms; legacy dialogs keep Inset24 and all
existing geometry defaults. See `docs/plans/wp-adaptive-popover.md` for exact
Paseo references, API, pending remote tests and V1/lead handoff requirements.

### Caller-owned dialog title actions

`DialogContent::with_header_actions(controls)` adds an optional trailing element
before the existing close button, through the same `dialog` renderer. Plain
struct literals still convert without actions; their geometry/defaults stay the
same. The title yields to controls on the shared24/16/8 inset/gap rails. Callers
retain and check their action context/ticket; the slot grants no host authority.
See `docs/plans/wp-dialog-header-actions.md` for references and current evidence.

`DialogSize::with_compact(CompactLayout)` replaces only the compact profile on
Normal, Wide or Configured, retaining its desktop geometry and body spacing.
Callers supply validated snap points without copying shared desktop constants;
legacy fitting90 and snap60/90 remain unchanged. See
`docs/plans/wp-dialog-compact.md` for source values and pending validation.

### Allocation block approval boundary (base 5 adapter)

`command_changes::Listed` projects every `ServicePortsView` field explicitly.
Until the approval card displays and compares the full allocation block, it
refuses any current or last-approved block, even with zero named services or
when the current set removes the old block. The approved-folder comparison
fallback also retains that refusal. A typed refusal has separate EN/KO
Fluent copy; it does not enable allocation, helpers or `PROJECT_FILE_KEYS`.
This keeps an unseen setting out of an approval digest while the native display
is implemented. Existing terminal refusal and head test cases remain intact.

The Usage area now consumes typed generic source/account reports when its method
family is assigned and supported; pending methods are never forced onto the wire.
Older nodes retain the protocol-23 saved-limit path. Source/window pins share
canonical source identities, and source disclosure grants remain separate from
the legacy global lookup consent. Only cached reads run passively. Current
implementation/evidence/deferred Session and plugin scope are recorded in
`docs/plans/wp-c6.md` and `docs/plans/wp-f3-sources.md`; this base merge itself is
not a feature, compiled-consumer or package acceptance claim.

`kit::external_link::external_link(id, Option<SharedString>, &tokens)` draws
Paseo's inline external link (label12, ArrowUpRight12, gap4, hitSlop8;
muted text and SVG both become foreground on hover). It receives no URL and
performs no OS action: callers keep their typed URL and opener. Use existing
Tooltips only when the source consumer needs a hint. `None` is arrow-only.
It has no button fill or private target override. Native Type::Meta supplies
12/16 regular metrics where Paseo leaves line height platform-defined;
accessibility/keyboard semantics remain the existing kit-wide gap.

button_with_design accepts ButtonDesign::Regular(ButtonConfig) or the typed
CircleConfig family through the same button body/input guard. CircleConfig
has no density/regular-size/kind fields: it is44 square, round, icon20, with
Surface (surface0/neutral border/foreground) or Danger (fixed palette red600,
red800,white), no hover or pressed override. Loading uses shared Small20 and
refuses clicks. Existing button_control and every legacy signature stay intact.
Button::aria_label forwards an explicit role/name without creating a keymap;
consumer accessibility/OS/first-use evidence remains unverified.

The additive popup::placement primitive measures one native child against a
captured whole trigger and flips/clamps it in prepaint. Menu and popover owners
can share its geometry while retaining their own focus, leases and actions;
legacy point anchors remain. Producer validation and limits are recorded in
docs/plans/shared-popup-placement.md; no consumer is migrated by the producer.

The shared combobox captures a private identity for each explicit opening.
Retained frame callbacks admit that opening before keys, outside/scrim, row/back
or implicit pointer focus; they cannot act on a later opening. Final dismissal
reuses the shared weak ReturnFocus policy; state replacement acknowledges actual
close before dropping its opener cycle. Existing signatures, placement and
geometry remain. Evidence and limits: `docs/plans/shared-picker-admission.md`.

### Identified form textarea

TextField::form_multiline_with_source takes the same checked FieldId callbacks
as a line, plus FormMinimum::Default (existing GOAT68/80) or Expanded
(Paseo schedule prompt96). One TextareaState/factory/listen, not another input
engine. Legacy Plain signatures/Enter/readonly/defaults stay unchanged.
SendOn remains exported at field::SendOn after moving with the constructor
family; field.rs now fits the ordinary size budget. Caller still checks original
form visit, current source id, connection and authority; FieldId alone is none
of those capabilities. New keyboard/Unicode/readonly/minimum cases are source
only at this checkpoint; narrow/source review and consumer proof remain owed.

### Devices queued delivery

Devices result envelopes now consume the canonical weak DeliveryGuard in the
real App receive handler. The actor seals successful data with its original
context; App checks after queue delivery before exposing it and retains only
that same weak proof for later frame/callback validation. A retired result
cannot install authority, rows or an invitation under copied Fleet facts.
A pending write becomes an unconfirmed notice, with field input retained and
no replay; an older full context cannot retire the successor. The guard and
bounded queue send are product paths. The admitted recorded-session lookup uses
the selected follow for its guarded subscription and catch-up; general resident
follow remains staged.
The native package is source preparation until its exact checks/review pass;
see docs/plans/wp-e2-device-fixtures.md for conditional testing dependencies.

`kit::SearchField` is the shared standalone filter profile over TextField's
one-line engine and bare renderer. It owns Search14/X14, the source420-point
maximum,34-point shell and focus palette; areas provide only localized placeholder
and the existing change callback. Its X uses the ordinary replacement event/undo
path and retains focus; navigation clear remains programmatic. Do not add search
chrome or another editor in an area. See docs/plans/shared-search-field.md for
the source values and unverified keyboard/accessibility/first-use boundaries. Exact corrected13c46693
Kit all-target Clippy and its two focused tests completed0; this is not a full
Kit suite, consumer UI or whole A9 gate. Selected-producer review remains distinct
from area first-use evidence.

Glyph declarations live once in kit/src/assets/inventory.rs; one macro
generates the existing Glyph, ALL and const path match in their original
module. Append future declarations there and keep the separate exhaustive
drawing match. The frozen pre-refactor order/path snapshot guards this
mechanical registry change; it does not approve new glyphs or consumer ink.

The additive kit `code_editor::DiffEditor` and `DiffDocumentEditor` are readonly
profiles of the existing source editor, with validated source-row metadata,
independent old/new states of the same caller lexer, optional mapped gutter/row
paint, full-height parent scrolling and owner caret reveal. They add no token
kind, syntax parser, palette, transport, repository authority or second engine.
Ordinary CodeEditor shares the same style factory and retains its existing
behavior. The diff-only style uses terminal blue at0.45 alpha, after Paseo
paint.web.ts paintSelection; the ordinary style stays unchanged. Both-theme
policy tests cover that value; actual selection-path readability remains a
capture obligation. Vendor patch7 and its precise source/runtime/paint limitations are in
spikes/release/patches/README.md. The optional `mapped_diff_audit` example is a
control-only capture surface, unbuilt/unrun; it cannot prove C3 first-use. This
isolated producer does not include C3 View/Link/app or any root-runtime changes.

Keyboard mechanics and the typed owner callback seam are described in
[the receiving plan](../../docs/plans/wp-commands-keyboard-producer.md).
This bounded mechanics cut does not imply a completed command center or feature
controller; receiving compilation and tests are recorded separately.
`TextField::select_all` uses the existing engine for line and multiline
fields. Rename consumes the shared typed `Editability` at dispatch/answer;
its `rename_element` profile wraps the same bare editor. The kit-internal
`field::settings_frame` shares only the inset-focus bridge with Appearance
profiles, leaving chrome to each profile and all events in the one engine.

`field::SecretField` is ADR0102's explicit secure single-line facade over the
same TextField engine/listen. It never loads an existing credential, reveals
input, returns the raw TextField or offers a text getter. Caller-localized
Absent/Set placeholders stay distinct from replacement input. Masking blocks
Copy/Cut in the engine; Paste retains existing editability/focus checks.
SecretEdit::Unchanged means no replacement, never deletion; SecretInput diagnostics
are redacted and its consumed value is only for the explicit secret-store boundary.
The engine's PasswordInput accessibility projection suppresses its value. Current
source/tests are unverified; no OS AT/IME/consumer/capture or persistence proof is
implied by that policy. Ordinary TextField APIs and defaults remain unchanged.

`kit::segmented::segmented_at` and `segment_at` take the shared `ControlSizing`
for source MD32/44 (inner28/40), with unchanged SM28/24. They share the legacy
renderer; source opt-ins add unselected pressed surface3 after hover surface2.
Existing `segmented`/`segment` remain pointer-sized with their original paint.
The caller owns the value and refuses disabled/current-value actions. Why and
pinned lines: `docs/plans/shared-segmented-sizing.md`.

`VirtualList::on_scroll` observes handled scroll input through GPUI's existing
handler, without exporting its stale visible_range or changing list motion.
Install once for the list owner; never query/reborrow the list during callback.
Exact source/real-window proof remains pending in `docs/plans/wp-c3-list-scroll.md`.

## Sending from the Paseo desktop

In the Paseo-backed desktop, open an existing agent and type in **Message
the agent…**. Select **Send** or press Enter on a desktop-width window.
Shift+Enter inserts a newline. Compact windows use the button. A running
agent shows **Queue** for one waiting prompt. **Cancel queue** returns the
draft to editing.

Use **Attach**, paste supported images and files, or drop files on the
composer. The editor shows the files for this agent and retains them through
a send. **Sent** means the authenticated daemon acknowledged the prompt.
The timeline displays subsequent conversation events. If a send fails after
dispatch may have started, **Retry** reuses its original message ID and body.

Validate this path in the integrated desktop gate using a disposable
Vessel daemon and synthetic agent. Observe Send, the Sent acknowledgement
and the exact prompt and response in the timeline. Include an active-turn
queue, a switch while a receipt is outstanding, and an uploaded file when
reporting those paths as verified. See
[ADR 0140](../../docs/adr/0140-paseo-composer-delivery.md).

The interaction successor shows pending provider requests above the chat
editor. Choose the provider's action, or fill its question form and select
**Submit answers**. The **Stop** button targets the current foreground turn.
**Stop acknowledged** is the daemon's reply. The timeline shows the agent's
subsequent state. The isolated desktop gate uses the mock provider to
exercise these actions against the same authenticated daemon. See
[ADR 0146](../../docs/adr/0146-paseo-agent-interactions.md).

### Schedules on the Vessel 1.0 GPUI desktop

Open **Schedules** on the selected daemon host. Select a row to inspect its
definition, change its status, edit its fields, or open **View runs** for
recorded output and failures. **New schedule** can use the selected
workspace directory or the selected existing agent as a starting point.
Use a daemon provider ID and an absolute directory for new agents. The
form accepts cron or an elapsed interval and offers an explicit switch
for the first run.

The integrated desktop gate exercises this route with the compatible
TypeScript daemon and an isolated schedule store. Include a second
holder or a reconnect to verify stale replies, and verify each write
against daemon list or inspect. See [ADR 0072](../../docs/adr/0072-schedules-screen.md#vessel-10-gpui-using-the-paseo-daemon).
