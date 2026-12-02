// The displayed history preview is local to this editor. Only user edits
// and owned ordinary attachments enter the draft checkpoint.

import { useEffect, useState } from "react";

import { useFleet, useFleetState } from "../../context";
import {
  type ComposerDraft,
  type ComposerDraftKey,
  composerDraft,
  unopenedDraft,
} from "../../data/composer-draft";
import type { DraftReceipt } from "../../data/composer-draft-view";
import {
  appendPills,
  type ContextPill,
  type ContextTray,
} from "../../data/context-tray";
import { useStore } from "../../data/store";
import type { Tray } from "../../data/tray";
import { retainTray } from "../../data/trays";

export interface DraftState {
  text: string;
  setText: (text: string) => void;
  latest: () => string;
  show: (text: string) => void;
  captureSend: (text: string) => (receipt?: DraftReceipt) => void;
  ready: boolean;
  note: string | null;
}

const NO_PILLS: readonly ContextPill[] = [];

export function useDraft(
  key: ComposerDraftKey | null,
  tray: Tray,
  context?: ContextTray,
): DraftState {
  const fleet = useFleet();
  const link = useFleetState((state) => state.link.kind === "open");
  const draft = key === null ? null : composerDraft(fleet, key);
  const [shown, setShown] = useState<{
    draft: ComposerDraft;
    text: string;
  } | null>(null);
  const state = useStore(draft?.view ?? unopenedDraft, (value) => value);

  useEffect(() => {
    if (draft === null) return undefined;
    const release = retainTray(tray);
    let stopTray: (() => void) | undefined;
    let stopContext: (() => void) | undefined;
    const capture = () => {
      draft.attachments(tray.items.get(), context?.pills.get() ?? NO_PILLS);
    };
    const bind = () => {
      const loaded = draft.view.get();
      if (stopTray !== undefined || !loaded.ready) return;
      tray.restore(loaded.files);
      if (context !== undefined && context.pills.get() !== loaded.context) {
        const existingPills = context.pills.get();
        context.pills.set(
          existingPills.length === 0
            ? loaded.context
            : appendPills(loaded.context, existingPills),
        );
      }
      stopTray = tray.items.subscribe(capture);
      stopContext = context?.pills.subscribe(capture);
      capture();
    };
    const stopView = draft.view.subscribe(bind);
    bind();
    const flush = () => {
      void draft.flush();
    };
    window.addEventListener("pagehide", flush);
    document.addEventListener("visibilitychange", flush);
    return () => {
      stopView();
      stopTray?.();
      stopContext?.();
      release();
      window.removeEventListener("pagehide", flush);
      document.removeEventListener("visibilitychange", flush);
      flush();
    };
  }, [context, draft, tray]);

  useEffect(() => {
    if (link && draft !== null) void draft.open().then(() => draft.flush());
  }, [draft, link]);

  return {
    ...state,
    note: state.problem ?? (state.saving ? "Saving draft…" : null),
    text: shown !== null && shown.draft === draft ? shown.text : state.text,
    latest: () => draft?.view.get().text ?? "",
    setText: (text) => {
      setShown(null);
      draft?.type(text);
    },
    show: (text) => {
      if (draft !== null) setShown({ draft, text });
    },
    captureSend: (text) => {
      const revision = draft?.textRevision() ?? 0;
      return (receipt) => {
        setShown(null);
        draft?.sent(text, revision, receipt);
      };
    },
  };
}
