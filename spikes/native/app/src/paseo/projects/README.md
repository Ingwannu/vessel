# Paseo hosts, projects and workspaces

The GPUI shell mounts the host picker with the managing daemon's client and mounts Projects with the currently selected daemon's client. The host picker reads the registered destinations from `hosts.list.request`. The shell selects the manager directly or opens a routed client that authenticates the destination identity. Activation creates a new selection entity and mounts the domain pages with that client's context.

`vessel-app-link::paseo::projects` decodes the registry responses into project, workspace and host descriptors. The GPUI Projects page updates the shared shell selection with the workspace ID and exact host path. Files, terminals and agents can then use the same workspace. A workspace can be selected before anyone creates an agent in it. The desktop Open Project entry reuses `ProjectDirectory::add_project` and publishes the authenticated project ID with `projects::select_project`. Entry points that open a workspace can publish the returned `Workspace` using `projects::select_opened`. If that selection arrives before the current directory contains it, Projects requests a fresh snapshot.

## Decision

- Use the daemon's separate project and workspace registries. A project can exist without a workspace, and the workspace list includes folders without agents. An agent-derived list would miss both cases.
- Follow the TS split between `project.add.request` for registering a project and `open_project_request` for finding or provisioning the workspace for a path. Clicking an existing workspace row uses its existing ID and avoids resolving its path to a different record.
- Page workspaces by project using the daemon cursor and name order. Activity and status can change while the user reads a page. Refresh fetches a new project snapshot and starts the selected project's workspace pages from the beginning.
- Use the existing Paseo transport and the GPUI kit. Our calls bind to the selected client's authenticated generation. Reconnect discards in-flight results and refreshes reads. Directory mutations require another user action after a disconnect.
- Use `directory_suggestions_request` for folder discovery on the selected daemon, with `~/` to browse its home. The daemon resolves typed paths when adding a project or opening a workspace. This leaves path interpretation and permission checks with the owning daemon.

## Integration and verification

Mount `projects::mount` for Projects and `projects::mount_hosts` for Hosts. `vessel-app-link` must expose `paseo::projects`. The desktop writer builds the assembled native app and runs the GPUI flows against an isolated Vessel 1 daemon. Exercise project registration with no workspaces, an existing agentless workspace, a worktree with a different checkout path, a second page, connection loss during a refresh, and a registered remote whose path and project names overlap the manager's. Keep the Electron artifact as the default. The source includes codec fixtures for workspace identity and cursor continuity.
