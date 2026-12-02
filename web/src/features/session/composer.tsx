// A running session's composer (GOAT's, on agent-orchestrator's box): the
// prompt with its attached files over it, then the add button, the
// context meter and the agent's controls, and the one primary button.
// Over the box: the prompts waiting in the node's queue, then a pending
// permission or a question the agent asks; on its top edge the `/` and
// `@` list.
//
// The log supplies the queue, and the bridge keeps the draft. Up and Down
// in an empty composer recall the session's sent prompts.

import { memo, useEffect, useMemo, useRef, useState } from "react";

import { useAgents } from "../../context";
import { agentName } from "../../data/agents";
import { hasConversation } from "../../data/delivery";
import { isLive } from "../../data/format";
import { canStartAgain } from "../../data/marks";
import { forgetOpening, openings } from "../../data/openings";
import { queueRows } from "../../data/queue-view";
import { recall, type Walk } from "../../data/recall";
import { useStore } from "../../data/store";
import { takeFirstSend } from "../../data/trays";
import { PromptBox } from "../compose/prompt-box";
import { useSessionRoot } from "../workspace/use-session-root";
import { SendButton } from "../compose/send-button";
import { useCaretAfterText } from "../compose/use-caret";
import { useSuggest } from "../compose/use-suggest";
import { useShortcut } from "../shortcuts/handlers";
import { AgentControls } from "./agent-controls";
import { AttachButton } from "./attach-button";
import { ComposerAttachmentStrip } from "./composer-attachment-strip";
import { ComposerDocks } from "./composer-docks";
import {
  type ComposerProps,
  promptsOf,
  sameComposerProps,
} from "./composer-props";
import { ContextRing } from "./context-ring";
import { EndedBanner } from "./ended-banner";
import { composerAction, composerPlaceholder } from "./composer-words";
import { type Editing, useComposerSend } from "./use-composer-send";
import { useLimits } from "./use-limits";
import { usePluginSlash } from "./use-plugin-slash";
import { useQueueActions } from "./use-queue-actions";
import { useSessionDraft } from "./use-session-draft";
import { useTrayTarget } from "./use-tray-target";

/** Drawn again only when something it shows changed, not for every frame
 * of records (composer-props.ts says why and what is compared). */
export const Composer = memo(function Composer({
  node,
  label,
  session,
  timeline,
}: ComposerProps) {
  const binding = useSessionDraft(node, session.id);
  const { draft, tray, owner, protocol, trayKey } = binding;
  const walk = useRef<Walk | null>(null);
  const area = useRef<HTMLTextAreaElement>(null);
  // A rewrite's caret is placed in the commit that shows its text, not a
  // frame later, where it undid a selection made meanwhile (use-caret.ts).
  const placeCaret = useCaretAfterText(area);
  useShortcut("focus-composer", () => {
    area.current?.focus();
    return area.current !== null;
  });
  const prompts = promptsOf(timeline.entries);
  const [editing, setEditing] = useState<Editing | null>(null);
  const cancelEdit = () => {
    setEditing(null);
  };
  const conversation = timeline.conversation;
  const pending = timeline.pending;
  const live = isLive(session);
  const modern = hasConversation(protocol);
  const harness = session.spec.harness;
  const agent = agentName(harness, useAgents(node));
  const abilities = conversation.abilities ?? session.abilities ?? null;
  const limits = useLimits(node, session.id, modern && live);
  useTrayTarget(tray, node, session.id, owner, live, abilities, limits, agent);
  const rows = useMemo(
    () => queueRows(conversation.queue),
    [conversation.queue],
  );
  // A first prompt from the new-session page on its way (data/openings.ts):
  // a message sent meanwhile is queued behind it (agent-orchestrator's
  // "Queue a follow-up while … gets ready"), and an empty box offers no
  // Stop; refused, it is back in the box, which says why until one goes.
  const opening = useStore(openings, (kept) => kept.get(session.id));
  const starting = opening?.state.kind === "sending";
  const refused =
    opening?.state.kind === "refused" ? opening.state.message : null;
  const sender = useComposerSend({
    node,
    session,
    timeline:
      starting && draft.text.trim() !== ""
        ? { ...timeline, inTurn: true }
        : timeline,
    protocol,
    binding,
    editing,
    setEditing,
    onSent: () => {
      walk.current = null;
      forgetOpening(session.id);
    },
  });
  const queueActions = useQueueActions({
    node,
    session: session.id,
    inTurn: timeline.inTurn,
    abilities,
    steerRefused: sender.steerRefused,
    onEdit: (row) => {
      area.current?.focus();
      sender.edit(row, () => {
        setEditing({ row, text: row.text });
      });
    },
  });
  const text = editing === null ? draft.text : editing.text;
  // The code panel's root (one object while it names the same place):
  // a new one per drawing restarted `@`'s search after every answer.
  const sessionRoot = useSessionRoot(node, session).root;
  const slash = usePluginSlash(node, session);
  const suggest = useSuggest({
    node,
    commands: modern ? slash.merge(conversation.commands) : [],
    root: sessionRoot,
    agent,
    text: area,
    apply: (next, caret) => {
      if (editing === null) {
        draft.setText(next);
      } else {
        setEditing({ ...editing, text: next });
      }
      placeCaret(next, caret);
    },
  });
  const blocked =
    !draft.ready || (pending !== null && !modern) || !live || sender.sending;
  // A session the new-session page made with files: its first prompt is
  // sent from here once the agent has said what it takes and the machine
  // its limits (data/trays.ts). Taken once, on the first render.
  const firstSend = useRef<boolean | null>(null);
  if (trayKey !== null) firstSend.current ??= takeFirstSend(trayKey);
  const canFirst =
    editing === null &&
    sender.plan.kind === "deliver" &&
    abilities !== null &&
    limits.kind === "read" &&
    !blocked;
  useEffect(() => {
    if (firstSend.current === true && canFirst) {
      firstSend.current = false;
      sender.send(false);
    }
  });
  return (
    <PromptBox
      label="Prompt"
      value={text}
      onChange={(next) => {
        sender.clearProblem();
        if (editing === null) {
          draft.setText(next);
        } else {
          setEditing({ ...editing, text: next });
        }
      }}
      textAreaRef={area}
      note={
        sender.problem !== null ? (
          <span className="prompt-problem" role="alert">
            {sender.problem}
          </span>
        ) : refused !== null ? (
          <span className="prompt-problem" role="alert">
            The first message was not sent: {refused}
          </span>
        ) : (
          (draft.note ?? undefined)
        )
      }
      onKey={(event) => {
        if (suggest.onKey(event)) {
          return true;
        }
        if (event.key === "Escape" && editing !== null) {
          cancelEdit();
          return true;
        }
        return false;
      }}
      onCaret={suggest.onCaret}
      menu={suggest.menu}
      onArrow={(key, caret) => {
        if (editing !== null) {
          return false;
        }
        const recalled = recall(key, caret, walk.current, prompts);
        if (recalled.kind === "pass") {
          return false;
        }
        walk.current = recalled.walk;
        draft.show(recalled.text);
        // Up leaves the caret at the start, so Up again goes older; Down
        // at the end (Paseo's edges).
        const at = key === "up" ? 0 : recalled.text.length;
        placeCaret(recalled.text, at);
        return true;
      }}
      disabled={blocked}
      placeholder={composerPlaceholder({
        pending: pending !== null,
        live,
        again: canStartAgain(session),
        plan: sender.plan,
        next: sender.next,
        modern,
        starting: starting ? agent : null,
      })}
      onSend={(other) => {
        if (editing === null) {
          sender.send(other);
        } else {
          sender.update();
        }
      }}
      {...(modern && live && limits.kind === "read"
        ? {
            onFiles: (files: File[]) => {
              tray.add(files);
            },
          }
        : {})}
      strip={
        <ComposerAttachmentStrip
          tray={tray}
          context={binding.context}
          source={{ node, session: session.id }}
          cancelEdit={editing === null ? null : cancelEdit}
        />
      }
      above={
        <>
          {!live && modern ? (
            <EndedBanner node={node} session={session} label={label} />
          ) : null}
          <ComposerDocks
            node={node}
            session={session.id}
            timeline={timeline}
            rows={rows}
            editing={editing?.row.id ?? null}
            actions={queueActions}
          />
        </>
      }
      controls={
        <>
          {modern && live ? <AttachButton tray={tray} limits={limits} /> : null}
          <ContextRing usage={conversation.usage} node={node} id={session.id} />
          <AgentControls
            node={node}
            session={session.id}
            harness={harness}
            agent={agent}
            options={timeline.options}
            protocol={protocol}
            live={live}
          />
        </>
      }
      action={
        <SendButton
          action={composerAction({
            plan: sender.plan,
            editing: editing !== null,
            blocked,
            sending: sender.sending,
            agent,
            steerRefused: sender.steerRefused,
            send: sender.send,
            stop: sender.stop,
            update: sender.update,
          })}
        />
      }
    />
  );
}, sameComposerProps);
