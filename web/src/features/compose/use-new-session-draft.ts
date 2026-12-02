import { useEffect, useMemo } from "react";

import { useFleet } from "../../context";
import {
  type ComposerDraft,
  type ComposerDraftKey,
  composerDraft,
} from "../../data/composer-draft";
import { launcherTrayKey } from "../../data/draft-session";
import { useStore } from "../../data/store";
import { trayOf } from "../../data/trays";
import { Tray } from "../../data/tray";
import type { SessionId, SessionPlace } from "../../wire/proto";
import { type DraftState, useDraft } from "./use-draft";

export interface WorkspaceDraft {
  place: SessionPlace | null;
  folder: string | null;
  key: ComposerDraftKey | null;
  done: (id: SessionId, transferred: boolean) => void;
  onDirtyChange: (dirty: boolean) => void;
}

export function useNewSessionDraft(workspace: WorkspaceDraft | undefined): {
  saved: DraftState;
  source: ComposerDraft | null;
  tray: Tray;
  trayKey: string | null;
} {
  const fleet = useFleet();
  const key: ComposerDraftKey | null =
    workspace === undefined ? { kind: "new" } : workspace.key;
  const source = key === null ? null : composerDraft(fleet, key);
  const trayKey = launcherTrayKey(workspace?.key);
  const tray = useMemo(
    () => (trayKey === null ? new Tray() : trayOf(trayKey)),
    [trayKey],
  );
  const saved = useDraft(key, tray);
  const hasFiles = useStore(tray.items, (items) => items.length > 0);
  const dirty = saved.text !== "" || hasFiles;
  const report = workspace?.onDirtyChange;
  useEffect(() => {
    report?.(dirty);
  }, [dirty, report]);
  return { saved, source, tray, trayKey };
}
