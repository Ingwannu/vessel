// Browser draft attachments and their upload receipts belong to the
// authenticated machine, even when two routes use the same session id.

import type { ComposerDraftKey } from "../bridge/composer-drafts";
import type { NodeKey, NodeStatus } from "../wire/bridge";
import type { NodeId, SessionId } from "../wire/proto";
import type { Fleet } from "./fleet";
import type { Outcome } from "./outcome";

type Connection = Extract<NodeStatus, { state: "connected" }>;

export function draftConnection(
  fleet: Fleet,
  node: NodeKey,
  owner: NodeId | null,
): Connection | null {
  const { link, statuses } = fleet.store.get();
  const status = statuses[node];
  return link.kind === "open" &&
    status?.state === "connected" &&
    status.node.id === owner
    ? status
    : null;
}

export function sessionTrayKey(owner: NodeId, session: SessionId): string {
  return JSON.stringify([owner, session]);
}

export function launcherTrayKey(
  key: ComposerDraftKey | null | undefined,
): string | null {
  if (key === undefined) return "new";
  return key === null ? null : JSON.stringify(key);
}

export async function onDraftConnection<T>(
  current: () => boolean,
  call: () => Promise<Outcome<T>>,
): Promise<Outcome<T>> {
  if (current()) {
    const result = await call();
    if (current()) return result;
  }
  return {
    ok: false,
    problem: {
      from: "op",
      reason: "disconnected",
      message: "Reconnect to the original machine to send this draft.",
    },
  };
}
