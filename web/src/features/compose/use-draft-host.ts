import { useState } from "react";

import { useFleetState } from "../../context";
import type { NodeKey } from "../../wire/bridge";
import type { NodeId } from "../../wire/proto";

/** A disconnected editor retains the last authenticated draft route. A
 * replacement machine using the same book name cannot adopt the editor. */
export function useDraftHost(node: NodeKey, place: string): NodeId | null {
  const offered = useFleetState((state) => {
    const status = state.statuses[node];
    return state.link.kind === "open" && status?.state === "connected"
      ? status.node.id
      : null;
  });
  const [held, setHeld] = useState({ node, place, owner: offered });
  if (
    held.node !== node ||
    held.place !== place ||
    (held.owner === null && offered !== null)
  ) {
    setHeld({ node, place, owner: offered });
    return offered;
  }
  return held.owner;
}
