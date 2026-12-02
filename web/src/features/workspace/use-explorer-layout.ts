// Explorer expansion is local view state, like the workspace tab layout.
// A stored path may have moved. The tree restores it only after a fresh
// listing of its parent confirms that it still names a visible directory.
import { useEffect, useState, type Dispatch, type SetStateAction } from "react";

import { Store, useStore } from "../../data/store";
import type { RelPath } from "../../wire/proto";

function kept(key: string): string | null {
  try {
    return window.localStorage.getItem(key);
  } catch {
    return null;
  }
}

function keep(key: string, value: string): void {
  try {
    window.localStorage.setItem(key, value);
  } catch {
    // With storage unavailable the mounted Explorer still responds to edits.
  }
}

function restoredFolders(key: string): ReadonlySet<RelPath> {
  try {
    const saved: unknown = JSON.parse(kept(key) ?? "null");
    if (Array.isArray(saved)) {
      return new Set(
        saved.filter(
          (path): path is string =>
            typeof path === "string" && path.split("/").length <= 5,
        ),
      );
    }
  } catch {
    // An obsolete or interrupted layout starts with the root.
  }
  return new Set();
}

const HIDDEN_KEY = "vessel.explorer.show-hidden";
const hidden = new Store(kept(HIDDEN_KEY) !== "false");

interface ExplorerLayout {
  folders: ReadonlySet<RelPath>;
  changeFolders: Dispatch<SetStateAction<ReadonlySet<RelPath>>>;
  showHidden: boolean;
  toggleHidden: () => void;
}

export function useExplorerLayout(scope: string): ExplorerLayout {
  const key = `vessel.explorer.folders:${scope}`;
  const [folders, changeFolders] = useState(() => restoredFolders(key));
  // Persist committed state. A late rename callback from an unmounted tab
  // must not overwrite the layout of a newly opened tab.
  useEffect(() => {
    keep(key, JSON.stringify([...folders]));
  }, [folders, key]);
  useEffect(() => {
    const syncHidden = (event: StorageEvent) => {
      if (event.key === HIDDEN_KEY || event.key === null) {
        hidden.set(kept(HIDDEN_KEY) !== "false");
      }
    };
    window.addEventListener("storage", syncHidden);
    return () => {
      window.removeEventListener("storage", syncHidden);
    };
  }, []);
  const showHidden = useStore(hidden, (value) => value);
  const toggleHidden = () => {
    const next = !hidden.get();
    keep(HIDDEN_KEY, String(next));
    hidden.set(next);
  };
  return { folders, changeFolders, showHidden, toggleHidden };
}
