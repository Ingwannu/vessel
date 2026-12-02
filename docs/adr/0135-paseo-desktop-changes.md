# ADR 0135 — Workspace Changes on the Paseo daemon

## Context

Vessel 1.0's GPUI Changes page needs the selected workspace's current branch
and working diff. The Paseo daemon already owns Git observation, comparison
base resolution, branch lookup and checkout policy. Its workspace directory
belongs to the authenticated daemon and may use a different OS path syntax.

## Decision

- The desktop shell supplies the selected host and a workspace ID plus its
  daemon directory. `app::paseo::changes` observes both and owns the branch
  picker, comparison, folds and virtual list. A changed selection or
  authenticated generation removes stale results and starts a fresh read.
- `link::paseo::changes` binds requests to that generation and directory. It
  reads `checkout_status_request` and `checkout.diff.get.request`, decodes
  typed payloads and projects them into the existing native Changes rows.
  The comparison uses Paseo's exact `comparisonBaseRef` for Committed and
  All changes. Uncommitted compares the index and working tree to HEAD.
- The branch combobox sends `branch_suggestions_request` for each settled
  search. Selecting a branch sends `checkout_switch_branch_request` once.
  The server requires a clean worktree. The page shows a refusal and
  rereads status after the attempt. Reconnect rereads without replaying it.
- Refresh sends `checkout.refresh.request` before reading the updated status
  and diff. The daemon invalidates its caches and owns their Git semantics.

## Alternatives and tradeoffs

The existing Rust node commands have a different root identity and protocol.
Invoking Git on the desktop would only handle local checkouts and duplicate
daemon policy. The native view's file headers, change rows and diff renderer
can be reused because their inputs are already typed presentation data.

Paseo serves a bounded structured JSON snapshot from the same comparison
engine used by its streaming diff. The finite read keeps ownership simple
when panels are retained across navigation and needs no daemon subscription
to release. A refresh, branch switch, comparison change or reconnect obtains
another snapshot. It costs a whole snapshot per read, has no live updates
for external edits and is limited by Paseo's JSON response budget. Missing
individual bodies and oversized snapshots have separate UI messages. Files
whose paths cannot be represented by the native path model are omitted with
a visible partial-results notice.

## Verification

Run the writer's combined native build and isolated GPUI gate. Open Changes
after selecting a fixture workspace. Check staged and unstaged text and line
numbers, fold and reopen a file, change a file externally and use Refresh.
On a clean fixture, select another branch and check both the displayed branch
and the checkout's HEAD. With local edits, check that a branch refusal leaves
the original branch and edits in place. Check a plain directory and switch
workspaces during a request to exercise selection ownership. The link's
source tests cover wire-to-row conversion and omission handling.
