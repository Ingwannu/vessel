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

## Creating an agent in an existing workspace

Select a workspace and open **New agent**. The form reads daemon profiles and the provider catalog for the selected checkout through the existing Settings client. It offers ready, enabled providers and profiles for those providers. Mode choices come from the same provider snapshot. The profile's remaining launch configuration travels with the submission. A retired profile mode requires a new choice so the form cannot silently switch the provider's launch permissions. A name and first prompt are optional.

The launch form keeps the exact project ID, workspace ID, checkout path, and authenticated host client. `agent.create.request` uses the daemon's workspace ID and a stable attempt key. The daemon allocates the agent ID. The app compares the receipt key, workspace, and agent snapshot before setting the shell's agent selection. The shell uses the shared selection notification to show Agents, whose timeline and composer consume the same ID. A late answer stays with its original workspace if a different workspace is selected. Opening another draft or closing the host's mount releases this form's editor state.

The pinned TypeScript client uses durable creation receipts to recover when the socket disappears. The native form keeps the submitted fields and queries `creation.subscribe.request` with `subscribe: false` when the user checks an uncertain attempt. It offers an explicit retry with the same intent only when the daemon has no receipt. A refused creation leaves the fields editable. If the daemon confirmed the agent and reported a first-prompt problem, the form keeps the draft and offers to open the confirmed agent.

The combined gate extension in `spikes/native/scripts/paseo-gate/agent_creation.py` uses G's running scenario and records a separate `agent-creation.tsv`. After the existing 17 flows, the writer calls `run_agent_creation(scenario)` on the follow-up source. The fixture creates two empty workspaces on the routed peer and a host profile for the mock provider, then drives native creation and checks the exact daemon scope, mode and first turn through the pinned TS SDK. It temporarily moves the second checkout to exercise a real refusal and the retained draft. The baseline ledger keeps its original flow set.
