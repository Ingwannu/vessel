// Settle only the accepted draft for this session. Queued blocks keep an independent lifetime.

import { useState } from "react";

import { useFleet } from "../../context";
import { cancelTurn, sendPrompt } from "../../data/calls";
import { promptContent, textPrompt } from "../../data/context-tray";
import { changeQueue, promptSession } from "../../data/conversation-calls";
import {
  hasConversation,
  nextDelivery,
  sendPlan,
  type SendPlan,
  type SendState,
} from "../../data/delivery";
import { draftConnection } from "../../data/draft-session";
import { isLive } from "../../data/format";
import { seedImage } from "../../data/images";
import { errorCode } from "../../data/outcome";
import { prefs } from "../../data/prefs";
import type { QueueRow } from "../../data/queue-view";
import { withText } from "../../data/queue-view";
import { useStore } from "../../data/store";
import type { Timeline } from "../../data/timeline-model";
import { fileKeysFor } from "../../data/tray-item";
import { toast } from "../../ui/toasts";
import type { NodeKey } from "../../wire/bridge";
import type { Delivery, SessionInfo } from "../../wire/proto";
import { usePluginSlash } from "./use-plugin-slash";
import { useQueueTake } from "./use-queue-take";
import type { SessionDraft } from "./use-session-draft";

/** A queued prompt open in the composer. */
export interface Editing {
  row: QueueRow;
  text: string;
}

export interface ComposerSend {
  plan: SendPlan;
  /** What a message would do while a turn runs (`nextDelivery`). */
  next: Delivery | null;
  sending: boolean;
  /** What the node or the tray refused, to say under the box. */
  problem: string | null;
  steerRefused: boolean;
  send: (other: boolean) => void;
  stop: () => void;
  /** Save the open edit (`editing`) to the node. */
  update: () => void;
  edit: (row: QueueRow, inline: () => void) => void;
  /** Forget what was refused (the text changed). */
  clearProblem: () => void;
}

export function useComposerSend({
  node,
  session,
  timeline,
  protocol,
  binding,
  editing,
  setEditing,
  onSent,
}: {
  node: NodeKey;
  session: SessionInfo;
  timeline: Timeline;
  protocol: number | null;
  binding: SessionDraft;
  editing: Editing | null;
  setEditing: (editing: Editing | null) => void;
  onSent: () => void;
}): ComposerSend {
  const fleet = useFleet();
  const { draft, tray, context, owner, trayKey } = binding;
  const admitted = () => draftConnection(fleet, node, owner);
  const slash = usePluginSlash(node, session);
  const preferred = useStore(prefs, (state) => state.values.composer.delivery);
  const [sending, setSending] = useState(false);
  const [problem, setProblem] = useState<string | null>(null);
  const [steerRefused, setSteerRefused] = useState(false);
  const pills = useStore(context.pills, (value) => value);
  const queuedBlocks = useStore(tray.queuedBlocks, (value) => value);
  const filled =
    useStore(tray.items, (items) => items.length > 0) ||
    pills.length > 0 ||
    queuedBlocks.length > 0;
  const edit = useQueueTake({
    node,
    session: session.id,
    protocol,
    queue: timeline.conversation.queue,
    eligible:
      draft.ready &&
      !sending &&
      editing === null &&
      !filled &&
      draft.text === "",
    draft,
    tray,
    trayKey,
  });
  const text = draft.text;
  const blocked =
    (timeline.pending !== null && !hasConversation(protocol)) || sending;
  const state: SendState = {
    protocol,
    live: isLive(session),
    inTurn: timeline.inTurn,
    filled: (editing?.text ?? text).trim() !== "" || filled,
    abilities: timeline.conversation.abilities ?? session.abilities ?? null,
    queue: timeline.conversation.queue,
    preferred,
    steerRefused,
    permissionWaits: timeline.pending !== null,
  };
  const plan = sendPlan(state);

  const send = (other: boolean) => {
    if (blocked || !draft.ready || editing !== null || tray.takingQueued) {
      return;
    }
    const connection = admitted();
    if (connection === null) return;
    const accepted = draft.captureSend(text);
    // A plugin's `/name args` runs its method instead (use-plugin-slash.ts).
    if (slash.run(text, filled)) {
      accepted();
      onSent();
      return;
    }
    switch (plan.kind) {
      case "idle":
      case "stop":
        return;
      case "send": {
        if (queuedBlocks.length > 0 || tray.items.get().length > 0) {
          setProblem("Reconnect to a machine that can send these attachments.");
          return;
        }
        // A machine before the conversation calls takes text only: the
        // pills' texts follow the words.
        const carried = pills;
        const prompt = textPrompt(text, carried);
        setSending(true);
        void sendPrompt(fleet, node, session.id, prompt).then((outcome) => {
          setSending(false);
          if (outcome.ok) {
            context.sent(carried);
            accepted({ files: [], context: carried });
            onSent();
          } else {
            setProblem(outcome.problem.message);
          }
        });
        return;
      }
      case "deliver":
        break;
    }
    const delivery =
      other && plan.alternate !== null ? plan.alternate : plan.delivery;
    setSending(true);
    setProblem(null);
    void (async () => {
      const ready = await tray.upload();
      if (ready.kind !== "ready") {
        setSending(false);
        setProblem(
          ready.kind === "blocked" ? ready.reason : "A file is still uploading",
        );
        return;
      }
      if (admitted() !== connection) {
        setSending(false);
        setProblem("Reconnect to the original machine to send this draft.");
        return;
      }
      const carried = context.pills.get();
      const files = fileKeysFor(tray.items.get(), ready.refs);
      const content = [
        ...promptContent(text, ready.refs, carried),
        ...queuedBlocks,
      ];
      const outcome = await promptSession(
        fleet,
        node,
        session.id,
        content,
        delivery,
      );
      setSending(false);
      if (outcome.ok) {
        tray.sent((ref, image) => {
          seedImage(node, session.id, ref.id, image);
        }, files);
        context.sent(carried);
        accepted({ files, context: carried });
        tray.queuedBlocks.update((blocks) =>
          blocks.filter((block) => !queuedBlocks.includes(block)),
        );
        onSent();
        return;
      }
      if (
        delivery === "steer" &&
        errorCode(outcome.problem) === "unsupported"
      ) {
        setSteerRefused(true);
      }
      setProblem(outcome.problem.message);
    })();
  };

  const update = () => {
    if (
      editing === null ||
      sending ||
      tray.takingQueued ||
      admitted() === null
    ) {
      return;
    }
    const current = timeline.conversation.queue?.entries.find(
      (entry) => entry.id === editing.row.id,
    );
    // Resolve a local command before recovering a vanished entry into the
    // composer, where that recovery would replace the separate draft.
    const hasAttachments =
      current?.content.some((block) => block.type !== "text") ??
      editing.row.attachments.length > 0;
    if (slash.run(editing.text, hasAttachments)) {
      return;
    }
    if (current === undefined) {
      toast("That message was already sent or removed.", "default");
      draft.setText(editing.text);
      setEditing(null);
      return;
    }
    setSending(true);
    void changeQueue(fleet, node, session.id, {
      change: "edit",
      entry: current.id,
      revision: current.revision,
      content: withText(current.content, editing.text.trim()),
    }).then((outcome) => {
      setSending(false);
      if (outcome.ok) {
        setEditing(null);
        return;
      }
      const code = errorCode(outcome.problem);
      if (code === "conflict") {
        toast(
          "This message was changed elsewhere. Update again to replace it with yours.",
          "default",
        );
      } else if (code === "not_found") {
        toast("That message was already sent or removed.", "default");
        draft.setText(editing.text);
        setEditing(null);
      } else {
        toast(outcome.problem.message, "error");
      }
    });
  };

  const stop = () => {
    if (admitted() === null) return;
    const turn = hasConversation(protocol) ? timeline.turn : null;
    void cancelTurn(fleet, node, session.id, turn).then((outcome) => {
      if (!outcome.ok) {
        toast(outcome.problem.message, "error");
      }
    });
  };

  const clearProblem = () => {
    if (problem !== null) {
      setProblem(null);
    }
  };
  return {
    plan,
    next: nextDelivery(state),
    sending,
    problem,
    steerRefused,
    send,
    stop,
    update,
    edit,
    clearProblem,
  };
}
