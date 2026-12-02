# ADR 0113: A new empty project directory, and `~` in project paths

Status: proposed (impl F, 2026-11-19; TRACKER 242-243 for the Add project
sheet, TRACKER 234; the coordinator's ruling 1 of
`docs/plans/wp-add-project-flow.md`). The coordinator recorded 0113 as this
ADR's number. The protocol, 34 (`PROJECT_DIRECTORY_PROTOCOL`),
the next after ADR 0111's 33, was assigned at the node-line merge.

## Context

Paseo's Add project sheet has a "New directory" method: choose a parent,
type a name, and the host makes that one empty folder and adds it as a
project (`project.create_directory.request {parentPath, name}`;
`server/src/server/project-directory-service.ts`, pinned 0.15.4):

- the name must be one name: not empty, no leading or trailing white
  space, not `.` or `..`, no `/`, `\` or NUL, not absolute, no drive
  prefix; the joined path must lie inside the parent;
- the parent must exist and be a directory (a leading `~` is the user's
  home);
- one non-recursive `mkdir`, then registration; when registration fails
  the folder is removed again (`rmdir`), and a failed removal is said
  separately;
- its errors: invalid name, parent not found, permission denied, exists,
  create failure, registration failure; no Git repository is started
  (survey row 244: Paseo has no Git init in this flow).

Vessel's node has `project.init`, which makes the folder with its parents,
runs `git init` and registers it. That is not Paseo's New directory (the
coordinator ruled for a call like Paseo's). Paseo's server also expands a
leading `~` in every project path it is given (`project.add`, a clone's
parent, a new directory's parent); Vessel's node takes absolute paths
only, while the sheet's rows (the suggested parents `~/dev`, `~`, a typed
`~/x`) are written with `~`.

## Decision

- New unary method `project.create_directory { parent, name }` (`operate`,
  forwardable; refused to an agent principal, as the other project
  writes) answering the new project (`ProjectInfo`). Its values are the
  registry's staged `CreateProjectDirectory` and `DirectoryName`
  (2026-11-15, ADR 0082's values without a row), which already hold
  Paseo's name rules, checked when the request is decoded. `parent` is a
  path, absolute or starting with `~` (the node user's home).
- The node resolves the parent (`~` expanded), requires an existing
  directory, joins the name, checks the result against the refused roots
  (`policy::check_root`, as every project root), makes it with one
  non-recursive `create_dir`, and registers it as a project without Git
  (`git: false`, its state `Ready`). When registration fails it removes
  the folder (`remove_dir`, which only removes it empty) and answers the
  registration failure; a failed removal is named in the message.
- Errors use the node's existing `WireError` and a message the sheet can
  display. An invalid name, relative parent or refused root is
  `invalid_request`; a missing or non-directory parent `not_found`;
  a target that exists or the projects' bound `conflict`; denied
  filesystem access `forbidden`; other disk failures `internal`.
- From the same protocol, `project.add`'s `path` and `project.clone`'s
  `parent` may also start with `~`, expanded the same way: only `~` alone
  or before `/`, to the node user's home that `folder.suggest` walks;
  `~user` stays relative and refused (the coordinator's confirmation,
  2026-11-19). An older node
  refuses such a path as relative (its message says so), and the sheet
  sends `~` paths only to a node of this protocol; for older nodes it
  sends what was typed, as today.
- The Add project sheet (page and native) offers New directory on a
  machine of this protocol, else disabled "Update this machine to create
  directories" (Paseo's words, host as machine).

## Alternatives

- `project.init` for New directory: it also runs `git init` and makes
  missing parents; ruled out by the coordinator.
- Expanding `~` in the clients: neither the page nor the app knows the
  node user's home (`node.info` does not say it); deriving it from
  `folder.suggest`'s `{path, shown}` pairs works only after a search and
  only on protocol 32.
- One Paseo error code per kind (`ErrorDetail` reasons): no client acts on
  the kind; the message is what is shown.

## Consequences

- One more method and protocol number; the guard, policy, forward policy,
  version tables, samples, TypeScript bindings and the client's unserved
  list carry it as every method.
- `~` is accepted by three project paths from protocol 34; everything
  else (a worktree path, a file path) stays absolute.
- A new directory is a project without Git until the person runs
  `git init` (a possible Git init action is listed after parity in the
  plan). That holds inside a Git working tree too: the new folder is
  registered as itself with `git: false`, not as the repository's top
  level (`project.add` resolves to the top level; Paseo's New directory
  registers the folder it made). The native app follows the same rule.

## Reclassifying an existing project

The project list refresh and re-adding the exact root can recognize Git
initialized outside Vessel. A `.git` marker only selects candidates for
inspection. The node opens the registered root through its normal root
policy and asks Git for its top level. A repository enclosing the folder
has a different top level and leaves the folder's classification alone.
The verified repository is written under the existing project admission
lock. Its ID, root, name and creation time are retained, and only then is
the new revision published. This makes Git actions available through the
original `WorkspaceRoot` and keeps sessions and workspace references valid.

New directory starts with the selected host and creates a single empty
folder. The parent step reuses the current host's project parents and
usual home suggestions. The form correlates its result with the submitting
visit and host. On native, Link uses that admission for the call and the
form rechecks the connection epoch before using its result. A success
from an earlier host or form visit cannot replace the current form or
open a workspace on another host.
