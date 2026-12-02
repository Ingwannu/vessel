# Open an existing directory

Paseo 0.18.1 (`57bdc689c`) keeps project registration and compatibility
workspace open separate. Add Project registers the selected directory and
opens a project-targeted draft. Compatibility open finds or creates a
foreground workspace and returns its durable descriptor. A fresh workspace
continues to have its own creation path.

## Admission and destination

Settings → Projects → Workspaces is the person-facing entry in both clients.
The chooser lists the selected node's registry, including archived entries.
The directory field asks `workspace.open_project`. A successful open selects
the acknowledged workspace by ID. Native draws a dedicated workspace route
with the captured Link connection. The browser address carries the node
alias, immutable node ID and workspace ID so reloading the page cannot read
an alias that has since been reassigned. Both pages read real registry
membership and display an empty workspace before any session is launched.

A workspace's archived state is read before Restore is offered. Restore
sends the exact ID and inspected revision to the same physical host.
A conflict requires a new inspection. The node reuses the retained restore
CAS. An ordinary local archive must still have its registered Ready project
at the recorded physical root, no schedule ownership and no unsettled
members. Managed recovery keeps its existing exclusive checkout ownership
proof. Opening or restoring never starts a session, provider or checkout.

The same directory-validation helper serves compatibility open and Add
Project. A capable peer can opt in to exact registration using
`project.add.exact_node`. It registers a Git child directory in its own right
without widening it to the enclosing repository or provisioning a workspace.
The original negotiated `project.add` shape and Git-root behavior continue
for older peers and existing CLI/API callers. The new request binds the
authenticated physical node before any filesystem write. Native Add Project
uses the same admitted connection for the optional exact-node field and for
its pending submission ticket. The typed row and system folder chooser
share this exchange. The clone watcher still owns its own pending ticket.

Opening an empty workspace stops at its inspected registry destination.
Starting a chat is a separate explicit Send from an admitted workspace
draft. Its leaf uses `workspace.session.create` with an independent threshold
and holds the original draft until the exact registered session acknowledges
its first prompt. See [the workspace draft lifecycle](wp-layout-residents.md#starting-a-retained-workspace-chat).

## Directory identity

The node chooses the oldest active foreground record for the exact
validated directory. Feed both project registration and workspace placement
through their existing serialized writers to preserve identity on retry,
under concurrency and across restart. Existing project roots may not be
silently widened to an ancestor. A managed or local archive uses its own
identity when it can be restored.

A fresh explicit directory open publishes its Local descriptor and Ready
reservation together under the existing registry savepoint. Archive uses
that reservation as the ownership proof. The writer validates the durable
project's exact backing and resolves concurrent open requests to one
identity with one registry revision increment. Reopening an existing Local
row keeps its identity, revision and ownership. Ordinary project-root
registration continues to serve legacy derived memberships.

Directory spellings are normalized lexically before inspection. An alias
keeps a distinct project identity in the existing project record, with the
verified canonical execution root recorded separately. Ordinary callers keep
using the canonical project. The registry associates local workspaces with
their exact project IDs, so aliases to the same directory can remain
distinct without changing execution authority. Retargeting a remembered
alias is refused. Files, Git and session placement always use the verified
execution root, including for an already-open alias after it is changed.

## Verification and activation

The CLI entry is `vessel workspace open DIRECTORY --expected-node NODE`. The
browser's workspace-directory fixture opens the same empty directory twice
and reloads that address before trying it with a different original node.
Native uses the regular Settings interaction fixtures for open and an
inspect–restore–reinspect sequence. Node fixtures exercise exact Git child
registration, concurrency, idle local restore, and retained file contents.

`OPEN_PROJECT_WORKSPACE_PROTOCOL` is assigned at 54 and exported in the
canonical declarations. The desktop and browser hide directory open from
peers below that threshold. Existing registry inspection and retained
restore continue using their assigned protocols.
