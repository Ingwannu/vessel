import { useCallback, useEffect, useRef, useState } from "react";

import { useFleet, useFleetState } from "../../context";
import type { Outcome } from "../../data/outcome";
import {
  type WorkspaceHost,
  readWorkspaceRegistry,
} from "../../data/workspace/directory-entry";
import type { RegistrySnapshot } from "../../wire/proto";

export function useWorkspaceRegistry({ node, owner }: WorkspaceHost): {
  result: Outcome<RegistrySnapshot> | null;
  refresh: () => Promise<void>;
} {
  const fleet = useFleet();
  const status = useFleetState((state) => state.statuses[node]);
  const serial = useRef(0);
  const [settled, setSettled] = useState<{
    status: typeof status;
    result: Outcome<RegistrySnapshot>;
  } | null>(null);
  const refresh = useCallback(async () => {
    const ticket = ++serial.current;
    const result = await readWorkspaceRegistry(fleet, { node, owner });
    if (serial.current === ticket) setSettled({ status, result });
  }, [fleet, node, owner, status]);
  useEffect(() => {
    void refresh();
    return () => {
      serial.current += 1;
    };
  }, [refresh]);
  return {
    result: settled?.status === status ? (settled?.result ?? null) : null,
    refresh,
  };
}
