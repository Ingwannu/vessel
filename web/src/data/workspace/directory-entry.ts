// A browser workspace address binds the alias and physical node before lifting
// a registry snapshot or mutation receipt into navigation.
import type { NodeKey, NodeStatus } from "../../wire/bridge";
import {
  OPEN_PROJECT_WORKSPACE_PROTOCOL,
  PROJECT_WORKSPACE_REGISTRY_PROTOCOL,
  WORKSPACE_RESTORE_PROTOCOL,
  type NodeId,
  type RegistrySnapshot,
  type WorkspaceDescriptor,
} from "../../wire/proto";
import type { Fleet } from "../fleet";
import { type Outcome, attempt } from "../outcome";

export interface WorkspaceHost {
  node: NodeKey;
  owner: NodeId;
}

type Live = Extract<NodeStatus, { state: "connected" }>;

function admission(fleet: Fleet, host: WorkspaceHost): Live | null {
  const status = fleet.store.get().statuses[host.node];
  return status?.state === "connected" && status.node.id === host.owner
    ? status
    : null;
}

const retired = {
  ok: false,
  problem: {
    from: "op",
    reason: "disconnected",
    message: "The original machine is no longer connected.",
  },
} as const;

async function onOriginalHost<T>(
  fleet: Fleet,
  host: WorkspaceHost,
  operation: () => Promise<T>,
): Promise<Outcome<T>> {
  const original = admission(fleet, host);
  if (original === null) return retired;
  const result = await attempt(operation);
  return admission(fleet, host) === original ? result : retired;
}

export async function readWorkspaceRegistry(
  fleet: Fleet,
  host: WorkspaceHost,
): Promise<Outcome<RegistrySnapshot>> {
  const result = await onOriginalHost(fleet, host, () =>
    fleet.bridge.call(host.node, "workspace.registry", { changed_from: null }),
  );
  return result.ok && result.value.node !== host.owner ? retired : result;
}

export function openWorkspaceDirectory(
  fleet: Fleet,
  host: WorkspaceHost,
  path: string,
): Promise<Outcome<WorkspaceDescriptor>> {
  return onOriginalHost(fleet, host, () =>
    fleet.bridge.call(host.node, "workspace.open_project", {
      node: host.owner,
      path,
    }),
  );
}

export function restoreInspectedWorkspace(
  fleet: Fleet,
  host: WorkspaceHost,
  archived: WorkspaceDescriptor,
): Promise<Outcome<null>> {
  return onOriginalHost(fleet, host, () =>
    fleet.bridge.call(host.node, "workspace.restore", {
      node: host.owner,
      workspace: archived.id,
      expected: archived.revision,
    }),
  );
}

function atLeast(version: number, threshold: number | null): boolean {
  return threshold !== null && version >= threshold;
}

export function supportsWorkspaceOpening(version: number): boolean {
  return atLeast(version, OPEN_PROJECT_WORKSPACE_PROTOCOL);
}

export function supportsWorkspaceRegistry(version: number): boolean {
  return atLeast(version, PROJECT_WORKSPACE_REGISTRY_PROTOCOL);
}

export function supportsWorkspaceRestore(version: number): boolean {
  return atLeast(version, WORKSPACE_RESTORE_PROTOCOL);
}
