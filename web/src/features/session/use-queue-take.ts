import { useFleet } from "../../context";
import { changeQueue } from "../../data/conversation-calls";
import { type QueueRow, promptText } from "../../data/queue-view";
import type { Tray } from "../../data/tray";
import { reserveQueueTake } from "../../data/trays";
import { toast } from "../../ui/toasts";
import type { NodeKey } from "../../wire/bridge";
import {
  GUARDED_QUEUE_REMOVE_PROTOCOL,
  type PromptQueue,
  type SessionId,
} from "../../wire/proto";
import type { DraftState } from "../compose/use-draft";

export function supportsQueueTake(
  protocol: number | null,
  required: number | null = GUARDED_QUEUE_REMOVE_PROTOCOL,
): boolean {
  return required !== null && protocol !== null && protocol >= required;
}

export function mergeTakenText(draft: string, taken: string): string {
  return draft === "" || taken === "" ? draft + taken : draft + "\n\n" + taken;
}

/** The acknowledged take still belongs to its original draft if the user
 * navigates or types during the request. Keep the whole queue snapshot
 * until the node compares its revision. */
export function useQueueTake({
  node,
  session,
  protocol,
  queue,
  eligible,
  draft,
  tray,
  trayKey,
}: {
  node: NodeKey;
  session: SessionId;
  protocol: number | null;
  queue: PromptQueue | null;
  eligible: boolean;
  draft: DraftState;
  tray: Tray;
  trayKey: string | null;
}): (row: QueueRow, inline: () => void) => void {
  const fleet = useFleet();
  return (row: QueueRow, inline: () => void) => {
    if (tray.takingQueued) return;
    if (!eligible || !supportsQueueTake(protocol)) {
      inline();
      return;
    }
    const entry = queue?.entries.find(
      (candidate) =>
        candidate.id === row.id && candidate.revision === row.revision,
    );
    if (entry === undefined) {
      toast("This message changed. Select it again from the queue.", "default");
      return;
    }
    if (trayKey === null || !reserveQueueTake(trayKey, tray)) {
      inline();
      return;
    }
    void changeQueue(fleet, node, session, {
      change: "remove",
      entry: row.id,
      expected_revision: row.revision,
    }).then((outcome) => {
      if (!outcome.ok) {
        const problem = outcome.problem;
        const uncertain =
          (problem.from === "call" &&
            problem.failure.kind === "disconnected") ||
          (problem.from === "op" && problem.reason === "disconnected");
        toast(
          uncertain
            ? "Removal was not confirmed. Check the queue before sending the recovered draft."
            : problem.message,
          "error",
        );
        if (!uncertain) {
          tray.takingQueued = false;
          return;
        }
      }
      draft.setText(mergeTakenText(draft.latest(), promptText(entry.content)));
      tray.queuedAttachments.recover(entry.content, { node, session });
      tray.takingQueued = false;
    });
  };
}
