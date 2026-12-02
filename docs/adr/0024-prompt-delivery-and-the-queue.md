# ADR 0024: How a prompt is delivered while a turn runs, and the queue

Status: accepted, 2026-11-11 (milestone 11, track A,
`docs/plans/backend-m11.md`, "Track A: contract" and its review; the
wire is protocol 10, `crates/vessel-proto/src/conversation/queue.rs`).

## Context

A person writes the next message while the agent still works: to wait
its turn, to correct the turn that runs, or to replace it. All three
references offer the three (agent-orchestrator's queue and steer routes,
GOAT's `queue_after_active`, `steer_active` and `restart_active`, Paseo's
`interrupt`, `steer` and its composer's queue). Before protocol 10 a
Vessel prompt sent during a turn was refused (`conflict`).

What the agents do with ACP's `session/prompt` during a turn differs, read
from their code on 2026-11-11: Claude's and Codex's adapters queue it,
Gemini cancels the running turn, OpenCode refuses it. Steering exists in
ACP only as an extension: an agent whose `initialize` answer carries
`_meta.steering.supported: true` takes `_session/steering { sessionId,
prompt, _meta.steering.idleBehavior }` and answers `injected`,
`promptRequired` (no turn runs) or `startedNewTurn`. Claude's adapter
0.100, `codex-acp` and OpenCode advertise it; Gemini does not.

Questions:

1. Who keeps the queue: a client, the node, or the agent?
2. What is "steer" for an agent that cannot take input mid-turn?
3. What happens to waiting prompts when a turn is cancelled, fails, or
   the session ends?
4. How are the races between a turn ending, the queue moving, a cancel
   and a steer settled?

## Options

**The queue**

1. In the client (Paseo): lost with the browser, invisible to another
   device, and its drain races each client's view of the turn.
2. In the agent: the adapters disagree on what a prompt mid-turn does,
   and a profile move replaces the agent process (and its queue).
3. In the node, as session state every client sees, kept by the store
   (agent-orchestrator and GOAT).

**Steering for an agent without the extension**

1. Interrupt and resend under the name "steer" (Paseo falls back to this
   silently).
2. Not offered; interrupt-and-send offered as what it is.

**Waiting prompts after a stop**

1. Drop them at a cancel (agent-orchestrator).
2. Hold them at a cancel, a failure and a restart, and let a person
   resume (GOAT).
3. Keep sending them.

## Decision

- **The node keeps the queue**, in the session's actor (`vessel-session`),
  logged whole as `queue_changed` and projected by the store, so it
  survives the page and the node. The actor is the one place every
  delivery passes, one at a time, with the turn state it publishes:
  nothing else can start a turn, so "is a turn running" and "start the
  next entry" never disagree.
- **Four deliveries** (`session.prompt`): `start` (refused during a turn,
  what `session.send` always did), `queue`, `steer` and `interrupt`.
  `steer` uses only the ACP extension and is refused (`unsupported`) for
  an agent without it, before anything is sent; the client knows from
  `AgentAbilities.steer`. `interrupt` cancels, waits (10 s) for the turn
  to end, then starts the prompt.
- **One entry per turn**, as GOAT does; agent-orchestrator merges every
  waiting entry into one turn, which loses where each prompt ends.
- **Held, never dropped**: a person's cancel, a failed turn, and a
  session ending with entries hold the queue (`QueueHold`), and a
  `resume` lets it go; an empty queue is never held, so a message typed
  after a stop starts at once. A cancel names the turn it means, so a
  cancel that lands after the queue started the next turn only holds the
  queue.
- **Steering races**: `promptRequired` (the turn ended first) starts the
  prompt if nothing runs, or puts it at the head of the queue if the
  queue already started a turn; `startedNewTurn` despite
  `promptRequired` is an error (its turn would never be logged).
  `steered` is logged when the agent says `injected`.
- **Bounded**: 32 entries and 128 KiB of content; none of the references
  bounds its queue.

## Why

The node is where every client and agent tool already meets, and the
only place a queue outlives a browser and agrees across devices. Holding
rather than dropping keeps the rule a person relies on: nothing waiting
is sent after they said stop, and nothing they wrote is lost. Steering
only where the agent takes it keeps milestone 11's rule (truth over
neatness): an interrupt under another name restarts the agent's work
cold.

## Initial prompt on CLI launch

[Decision Log]

- Purpose. Let a person submit a structured session's first prompt in the
  same CLI invocation as session creation, including detached runs.
- Constraints. Prompt text is validated before connection or placement.
  Creation and delivery have separate receipts.
- Decision. After creation returns the session ID, send one plain structured
  input through the same `session.send` path as ordinary `vessel send`.
  Keep the existing queue, steer and interrupt behavior. Report the confirmed
  session ID and the underlying call error if delivery is unconfirmed.
- Alternatives. Writing through an attachment or terminal would introduce
  mode-specific input behavior. An atomic create-and-prompt call requires a
  server settlement contract.
- Effects. The CLI never retries the initial delivery. Detached success
  continues to print only the session ID. After a delivery error, the
  confirmed session stays available for inspection.

## Consequences

- Every prompt goes through the session's actor; while it waits for the
  agent's answer the actor keeps publishing the agent's output, or a
  full output queue would stall the agent that has to answer.
- The log carries the whole queue at each change (at most 128 KiB per
  record); retention counts it like any record.
- Any turn that ends `cancelled` holds what waits, not only a person's
  cancel: a forced move's cancel, or an agent cancelling on its own,
  also stops the queue, since nobody asked for the next entry then.
  An interrupt's cancel is the exception: its own prompt starts next.
- The actor counts the turns it started and the ends it published
  rather than keeping a flag: a turn's end can be in the log before the
  agent's answer to its prompt reaches the actor.
- An entry is checked again when it is sent; one an agent no longer
  takes (after a move or a start again) holds the queue with a log line
  instead of failing a turn.
- No idempotency key: a call that may or may not have run is reported so
  to its caller, who sees the queue and decides.
## Waiting from the CLI

[Decision Log]

- Purpose. Let a person or script wait for a structured session to finish
  its work or ask for input, following Paseo's CLI workflow.
- Existing assets. The session snapshot includes the same activity and next
  sequence used by the board and event stream.
- Decision. Take one snapshot, follow from its cursor when needed, and
  confirm current activity at a transition. This handles a permission
  request answered before the CLI reads it and a queued turn that starts
  after a prior turn ends. Stream errors and an optional timeout end the
  command with the existing turn left alone.
- Alternatives. Polling risks missing short transitions and spends calls
  while the session is silent. Folding all historical prompts duplicates
  the node's activity reducer. The existing snapshot and stream cover the
  wait without additional wire fields.
- Effects. The CLI reports the resulting activity and session ID. It does
  not collect Paseo's optional activity transcript. An older node without
  activity data cannot confirm that a running session is idle.

## Edit a waiting prompt in the composer

Paseo 0.15.4 moves a waiting prompt into the composer
(`packages/app/src/composer/index.tsx:1935–1945`). Local slash commands
resolve before a prompt is queued (`1457–1474,1978–1984`).

Vessel owns the queue in its session actor. A client loading a row can
only move the exact revision it read. `session.queue` Remove takes an
optional `expected_revision`. The actor compares it before touching the
queue or its hold. A stale revision returns conflict, and a disappeared
entry returns not found. Edits at the revision limit refuse further
updates so an old revision cannot refer to replacement content.

Unguarded Remove keeps its original wire and behavior. The field uses
the typed call's admission and forwarding rules so an older hop cannot
erase the guard. `GUARDED_QUEUE_REMOVE_PROTOCOL` is assigned 52. Earlier
peers can use ordinary Remove and the inline editor. The generated wire
declarations carry the same threshold as the Rust capability.

Clients keep the loaded content until the node answers. A successful
take puts the text and existing nontext blocks into the session draft
and uses ordinary composer delivery, including local slash routing.
A native take retains the authenticated connection that owned the row
so a reused machine name cannot redirect removal to a replacement peer.
The app keeps an acknowledged restore with its original draft even when
the shared editor switches sessions before the next paint.
If a native merge exceeds the device draft limit, the app retains the
bounded combination for navigation and saves the taken text by itself.
Each input can fit alone, so applying the device limit to both together
would lose the text of a row the node already removed. Restart recovers
the taken text alone until the combined draft is edited back within the
device limit, and carried attachment references use the open app's tray.
A refusal leaves the draft intact. A disconnected reply is uncertain:
the client keeps a local copy for recovery and tells the user to check
the queue. An already populated composer or a peer without the
capability uses the existing in-place editor. This preserves unrelated
draft content while keeping one pending take per composer.
