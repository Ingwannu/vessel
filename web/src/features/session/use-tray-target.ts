// Where a session's attached files go: the session's upload calls, what
// its agent takes and the node's limits, given to the tray once all are
// known and the session runs; nowhere otherwise (the files wait, checked
// once there is somewhere).

import { useEffect } from "react";

import { useFleet, useFleetState } from "../../context";
import {
  beginUpload,
  finishUpload,
  writeUpload,
} from "../../data/conversation-calls";
import { draftConnection, onDraftConnection } from "../../data/draft-session";
import type { Tray } from "../../data/tray";
import type { NodeKey } from "../../wire/bridge";
import type { AgentAbilities, NodeId, SessionId } from "../../wire/proto";
import type { Limits } from "./use-limits";

export function useTrayTarget(
  tray: Tray,
  node: NodeKey,
  session: SessionId,
  owner: NodeId | null,
  live: boolean,
  abilities: AgentAbilities | null,
  limits: Limits,
  agent: string,
): void {
  const fleet = useFleet();
  const connection = useFleetState(() => draftConnection(fleet, node, owner));
  const read = limits.kind === "read" ? limits.limits : null;
  useEffect(() => {
    if (!live || read === null || connection === null) {
      tray.target(null);
      return;
    }
    const current = () => draftConnection(fleet, node, owner) === connection;
    tray.target({
      calls: {
        begin: (name, mime, size) =>
          onDraftConnection(current, () =>
            beginUpload(fleet, node, session, name, mime, size),
          ),
        write: (upload, offset, data) =>
          onDraftConnection(current, () =>
            writeUpload(fleet, node, upload, offset, data),
          ),
        finish: (upload) =>
          onDraftConnection(current, () => finishUpload(fleet, node, upload)),
      },
      abilities,
      limits: read,
      agent,
    });
  }, [
    tray,
    fleet,
    node,
    session,
    owner,
    connection,
    live,
    abilities,
    read,
    agent,
  ]);
}
