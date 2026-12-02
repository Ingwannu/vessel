// The machine's folders for the Add project sheet's field: asked 250 ms
// after the last key (Paseo's debounce), up to 30 (`folder.suggest`,
// ADR 0112), on the pages that search folders; nothing below its protocol
// (plan difference 3). The answer is kept with its machine and text
// (`data/workspace/add-project/folders.ts`).

import { useEffect, useState } from "react";

import type { Fleet } from "../../data/fleet";
import { askFolders } from "../../data/workspace/add-project/calls";
import {
  type FolderAnswer,
  folderAnswer,
  type MachineFolders,
  machineFolders,
} from "../../data/workspace/add-project/folders";
import type { NodeKey, NodeStatus } from "../../wire/bridge";
import { HOST_FOLDERS_PROTOCOL } from "../../wire/proto";

export function useMachineFolders(
  fleet: Fleet,
  node: NodeKey | null,
  query: string,
  /** Whether the page searches folders (and the machine can). */
  wanted: boolean,
  status: NodeStatus | undefined,
): MachineFolders {
  const [debounced, setDebounced] = useState(query);
  useEffect(() => {
    const timer = setTimeout(() => {
      setDebounced(query);
    }, 250);
    return () => {
      clearTimeout(timer);
    };
  }, [query]);
  const searches =
    wanted &&
    node !== null &&
    status?.state === "connected" &&
    status.protocol >= HOST_FOLDERS_PROTOCOL;
  const [answer, setAnswer] = useState<{
    status: NodeStatus;
    value: FolderAnswer;
  } | null>(null);
  useEffect(() => {
    if (!searches || debounced !== query) return;
    const asked = node;
    let current = true;
    void askFolders(fleet, asked, query).then((outcome) => {
      if (current && fleet.store.get().statuses[asked] === status) {
        setAnswer({ status, value: folderAnswer(asked, query, outcome) });
      }
    });
    return () => {
      current = false;
    };
  }, [fleet, node, status, debounced, query, searches]);
  return machineFolders(
    answer?.status === status ? (answer?.value ?? null) : null,
    node,
    query,
    searches,
  );
}
