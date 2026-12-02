# Retained managed checkout lifecycle

The merge observer can call `Workspaces::archive_workspace_retaining_checkout`
with an exact `WorkspaceId`, the observed `RegistryRevision` and the existing
`WorkspaceActors` adapter. It owns the merge observation, Git eligibility and
any deduplication across restores. It must also establish its own authority
before calling the lifecycle operation.

Paseo 0.15.4's `auto-archive-on-merge/archive-if-safe.ts` uses the normal
archive service, whose `maybeRemoveDirectory` may delete an unreferenced owned
checkout. Vessel's scheduled cleanup and the TRACKER 849 manual candidate also
have backing removal paths. A merge consumer that promises to retain the
checkout needs a lifecycle transition with no removal or teardown effects.

The operation uses the existing project admission and worktree start fence to
hold the checked backing idle through the Store commit. It refuses live actors,
worktree occupancy, starts, setup and unconfirmed joins. The writer compares the
revision, the exact exclusive managed reservation and the durable worktree row.
Outstanding archive claims and schedule bindings retain their own authority.
The writer atomically publishes `Archived` and keeps the existing reservation,
membership, title and backing. An immediate retry at the same resulting revision
does not overwrite the archive time or publish a second change.

`Workspaces::restore_retained_workspace` reopens the recorded checkout after
the same physical root and ownership reinspection. It advances the exact
archived revision to `Active`. Old archive requests cannot cross that revision.
The restoring call reads the existing backing and performs no checkout creation,
setup or actor launch. Explicit worktree removal through the existing lifecycle
can make a later restore ineligible. General restore with missing backing is
outside this operation.

## Authenticated retained restore

Starting at protocol 51, `workspace.restore` uses the guarded registry
service on the owning node. A person with Operate can inspect the
archive using `workspace show`, then run:

```text
vessel --node <selector> workspace restore <workspace-id> --expected-node <node-id> --at-revision <revision>
```

The node compares its immutable ID with the one supplied from inspection before
reading the workspace. The registry must still show the supplied revision in
`Archived` before the server enters the retained compare-and-set. A display
name, path, or newly selected host cannot bind an earlier inspection to the
right target. Concurrent changes at the writer still have to pass the existing
retained lifecycle checks. A retry after the record has already become Active
receives Conflict. Inspecting the record again resolves an uncertain reply
without mutating a later archive.

Pinned Paseo 0.15.4 calls the retained-directory case `unarchive`. Vessel's
entry covers owned, existing managed worktrees and returns success after the
registry write. Recovery that recreates missing backing requires a separate
provisioning decision. Restoring does not run setup or resume archived sessions.
The archive transition's automation caller is separate. The Rust capability
constant is the source for the shared TypeScript declaration.

The service fixture exercises permission refusal, wrong-node and stale revision
conflicts, and retained contents after successful restore. An owner peer offers
only the version immediately below the assigned threshold and sends the exact
restore through the server admission path. It can still inspect the archive.
The descriptor and checkout stay intact until the supported connection
restores it. While staging, the fixture checks both raw and SDK unassigned
refusal.

`workspace show` prints the revision in every lifecycle state so operators can
reinspect after a restore. The CLI fixture passes the node and revision printed
by the archived inspection into the actual command. It confirms that the active
record advances by one revision and keeps the same checkout and a local edit
to a tracked file. The staged fixture checks refusal with the same inputs and
unchanged inspection. The writer runs these commands on the activated tree:

```sh
cargo test --locked -p vessel-node --lib authenticated_restore_binds_node_revision_and_retained_checkout
cargo test --locked -p vessel-cli --test cli workspace_registry::
```

The focused node fixture provisions a real temporary Git worktree, records a
tracked sentinel and verifies refusal with admitted starts or a live actor. It
archives, reopens the Store, verifies the retained metadata and restores the same
checkout. Run `cargo test -p vessel-node --lib
retained_archive_and_restore_reuse_the_exact_tracked_checkout` in the build gate.
