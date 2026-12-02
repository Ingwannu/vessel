import { useMemo } from "react";

import { useFleetState } from "../../context";

import { contextOf, ContextTray } from "../../data/context-tray";
import { sessionTrayKey } from "../../data/draft-session";
import { trayOf } from "../../data/trays";
import { Tray } from "../../data/tray";
import type { NodeKey } from "../../wire/bridge";
import type { NodeId, SessionId } from "../../wire/proto";
import { type DraftState, useDraft } from "../compose/use-draft";
import { useDraftHost } from "../compose/use-draft-host";

export interface SessionDraft {
  draft: DraftState;
  tray: Tray;
  context: ContextTray;
  owner: NodeId | null;
  protocol: number | null;
  trayKey: string | null;
}

export function useSessionDraft(
  node: NodeKey,
  session: SessionId,
): SessionDraft {
  const owner = useDraftHost(node, session);
  const protocol = useFleetState((state) => {
    const status = state.statuses[node];
    return state.link.kind === "open" &&
      status?.state === "connected" &&
      status.node.id === owner
      ? status.protocol
      : null;
  });
  const trayKey = owner === null ? null : sessionTrayKey(owner, session);
  const tray = useMemo(
    () => (trayKey === null ? new Tray() : trayOf(trayKey)),
    [trayKey],
  );
  const context = useMemo(
    () => (trayKey === null ? new ContextTray() : contextOf(trayKey)),
    [trayKey],
  );
  const draft = useDraft(
    owner === null ? null : { kind: "session", node: owner, session },
    tray,
    context,
  );
  return { draft, tray, context, owner, protocol, trayKey };
}
