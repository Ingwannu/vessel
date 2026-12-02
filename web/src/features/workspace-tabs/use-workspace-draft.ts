import { useFleet } from "../../context";
import {
  type ComposerDraftKey,
  composerDraft,
} from "../../data/composer-draft";
import { launcherTrayKey } from "../../data/draft-session";
import { trayOf } from "../../data/trays";
import { toast } from "../../ui/toasts";
import type { NodeKey } from "../../wire/bridge";
import type { SessionId, WorkspaceRoot } from "../../wire/proto";
import { useDraftHost } from "../compose/use-draft-host";

export function useWorkspaceDraft(
  node: NodeKey,
  anchor: SessionId,
  root: WorkspaceRoot | null,
): { draftKey: ComposerDraftKey | null; discard: (close: () => void) => void } {
  const fleet = useFleet();
  const owner = useDraftHost(node, anchor);
  const draftKey: ComposerDraftKey | null =
    owner === null
      ? null
      : {
          kind: "workspace",
          node: owner,
          place: root ?? { kind: "session", session: anchor },
        };
  return {
    draftKey,
    discard(close) {
      if (draftKey === null) {
        toast(
          "Reconnect to the original machine to discard this draft.",
          "error",
        );
        return;
      }
      const draft = composerDraft(fleet, draftKey);
      void draft.abandon().then((closed) => {
        if (closed) {
          const key = launcherTrayKey(draftKey);
          if (key !== null) trayOf(key).dispose();
          close();
        } else
          toast(
            draft.view.get().problem ?? "The draft was kept open.",
            "error",
          );
      });
    },
  };
}
