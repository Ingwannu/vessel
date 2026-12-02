// What the new-session page does once the session exists: its first
// message on its way (data/openings.ts; with files, data/trays.ts), and
// the start kept for the machine (data/defaults.ts). Divided from
// new-session.tsx, which decides when.

import { rememberStart } from "../../data/defaults";
import type {
  ComposerDraft,
  ComposerDraftKey,
} from "../../data/composer-draft";
import { draftConnection, sessionTrayKey } from "../../data/draft-session";
import type { Fleet } from "../../data/fleet";
import type { Draft, OptionsState } from "../../data/new-session";
import { deliverOpening } from "../../data/openings";
import { keptChoices } from "../../data/picks";
import { prefer } from "../../data/prefs";
import type { DraftFile } from "../../data/tray-item";
import { handOver, sendWhenReady, trayOf } from "../../data/trays";
import { toast } from "../../ui/toasts";
import type { NodeKey } from "../../wire/bridge";
import type {
  HarnessKind,
  NodeId,
  SessionId,
  SessionSpec,
} from "../../wire/proto";

/** Send `prompt` to the new session `session` without waiting on it. */
export async function sendFirst(
  fleet: Fleet,
  start: {
    node: NodeKey;
    owner: NodeId;
    session: SessionId;
    spec: SessionSpec;
    source: ComposerDraft;
    tray: string;
    held: { text: string; files: readonly DraftFile[]; revision: number };
  },
): Promise<boolean> {
  const { node, owner, session, source, spec, tray, held } = start;
  const sameDraft = () =>
    source.textRevision() === held.revision &&
    source.view.get().files === held.files;
  const connection = draftConnection(fleet, node, owner);
  if (connection === null || !sameDraft()) return false;
  const prompt = held.text.trim();
  if (spec.mode !== "structured") {
    source.sent(held.text, held.revision);
    return true;
  }
  const target: ComposerDraftKey = { kind: "session", node: owner, session };
  if (trayOf(tray).items.get().length > 0) {
    if (!(await source.transfer(target, sameDraft))) return false;
    const key = sessionTrayKey(owner, session);
    handOver(tray, key);
    if (draftConnection(fleet, node, owner) === connection) sendWhenReady(key);
    return true;
  }
  if (prompt === "") {
    return true;
  }
  void deliverOpening(fleet, node, session, prompt).then(async (state) => {
    if (state.kind === "sent") {
      source.sent(held.text, held.revision);
      return;
    }
    if (state.kind !== "refused") return;
    // A later edit stays in the source editor. A destination with its
    // own draft is also kept by refusing the move.
    const moved = await source.transfer(target, sameDraft);
    toast(
      `The first message was not sent: ${state.message} ${moved ? "It is back in the session's box." : "Check the original draft."}`,
      "error",
    );
  });
  return true;
}

/** Keep `agent` and what `draft` started it with as what a new session
 * on `node` starts with: every choice the agent offers (`keptChoices`),
 * or the remembered ones as they were when the agent had not said what
 * it offers. Only the four are kept per machine (`agent` is `null` for
 * an added one). */
export function rememberStarted(
  fleet: Fleet,
  node: NodeId | null,
  agent: HarnessKind | null,
  draft: Pick<Draft, "profile" | "picks">,
  options: OptionsState,
): void {
  if (node === null || agent === null) {
    return;
  }
  const choices = keptChoices(
    options.kind === "ready" ? options.options : null,
    draft.picks,
  );
  for (const kept of rememberStart(node, agent, draft.profile, choices)) {
    void prefer(fleet, kept);
  }
}
