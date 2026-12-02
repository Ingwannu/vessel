# ADR 0033: Schedules, time, who a run acts as, the starter told, saved prompts

Status: accepted, 2026-11-12 (milestone 11, track D,
`docs/plans/backend-m11.md`, "Track D: contract" and its review; the wire
is protocol 11, `crates/vessel-proto/src/automation/`; the node's part is
`crates/vessel-node/src/automation/`).

## Context

The owner asked that Vessel do nearly everything agent-orchestrator, GOAT
and Paseo do. All three run agents on their own: agent-orchestrator's
automations (RRULE or a narrow cron, a time zone, run history, bounded
catch-up), GOAT's scheduled tasks (an interval, a time of day, a webhook;
a launch-watch that tells the launching thread when a launched one ends),
Paseo's schedules and heartbeats (cron, a time zone, a run cap, an expiry,
run now; finish subscriptions). agent-orchestrator alone saves prompts
(Cues). Before protocol 11 Vessel had none of these: an agent that started
a session had to wait on it.

Running something later, unattended, raises questions the references
answer differently or not at all:

1. What grammar says when, and which code computes the next time?
2. What happens at a daylight-saving gap or fold, when the node was
   stopped across due times, when the clock steps?
3. Whom does a run act as, and how is an agent kept from using a schedule
   to outlive or outgrow its session?
4. What does a run leave behind, and what if nobody is there?
5. How is a session's starter told, without two sessions waking each other
   for ever?
6. Where do saved prompts live, and is a prompt in a repository's file
   someone else's code?

## Options

**Grammar**

1. RRULE (agent-orchestrator, through `rrule-go`): the most expressive; a
   large grammar (RFC 5545 with DTSTART, rebasing on a zone change), used
   by one reference, which itself narrows cron to daily and weekly times.
2. Five-field cron and an elapsed interval (Paseo, GOAT's interval): what
   two references and every cron agree on.

**Computing the next time**

1. A cron crate: `cron` needs a seconds field and has open reports of
   daylight-saving mistakes; `croner` brings `chrono-tz`'s generated zone
   tables and its own rules for gaps and folds.
2. Paseo's way: step a real instant one minute at a time and read the
   wall clock (a year of minutes per search; a time a gap skips never
   runs).
3. Walk wall-clock minutes that match, field by field, and turn each into
   an instant by the zone's rules, with a maintained zone database.

**The zone database**: `chrono-tz` (code generated at build), the
operating system's (`/usr/share/zoneinfo`; nothing on Windows), or
`jiff`'s bundled copy.

**Waking**: a ticker (agent-orchestrator 15 s, GOAT 5 s, Paseo 1 s reading
every schedule's file), or a sleep until the earliest due time.

**Missed due times**: several runs (agent-orchestrator, up to 3), one
(GOAT, Paseo during a run), none (Paseo at start).

**Who a run acts as**: nothing (agent-orchestrator, Paseo), the creator
and a ceiling stored (GOAT), the definer rebuilt at each run.

**The starter told**: steered into the starter's running turn (Paseo),
queued after it (GOAT); per prompt (Paseo) or per launched thread (GOAT);
loop guard by ignoring the reverse watch's own run (GOAT) or none (Paseo).

**Saved prompts**: in the node (agent-orchestrator), in a file of the
repository.

## Decision

**1. Grammar.** Five-field cron (lists, ranges, steps on `*` or a range,
month and day names, the `@daily`-style shorthands; no seconds, `L`, `W`,
`#`, `?`, no step on a single value, no wrapping range) with an IANA zone,
and `every` (60 s to 366 days of elapsed time, from an anchor the node
fills when it is left out). No RRULE: cron says what agent-orchestrator's
templates say, `every` the intervals cron cannot ("every 14 days"), and a
later `Cadence` variant can add RRULE without changing the rest (`Cadence`
has `unknown`). Parsed in `vessel-proto` into bit sets, so a client knows
before sending whether the node will take an expression.

**2. Computing.** Option 3, written here (two hundred lines and their
tests): `vessel-node`'s `automation::time` walks matching wall-clock
minutes and asks `jiff`, with its bundled IANA database, how each maps to
an instant. The rules:

- A time a gap skips runs once, at the instant of the jump (Vixie cron's
  rule: `30 2 * * *` in New York on the spring night runs at 03:00 EDT);
  several times in one gap, and the hour after it, make one run, since
  the next due time is always strictly after the last.
- A time a fold repeats runs once, the first time, for every expression
  (Cronie runs a `*`-hour expression in both passes; here a cron is about
  the wall clock and `every` is the elapsed rhythm).
- A cron with no matching day within 8 years is refused (`0 0 30 2 *`);
  every expression that matches some day matches one within 8 years.
- The bundled database, not the system's: the same times on every
  platform and in every test, and the node reads no zone file. The cost:
  a zone whose rules change after a release is computed by the old rules
  until the next.

**3. Waking and missing.**

- The scheduler is one task owning the schedules; due times are instants
  in an ordered index. It sleeps until the first, at most 10 minutes at a
  time (a clock stepped forward is noticed within 10 minutes), and wakes
  on every change. A wake looks at the index's first entry, never at
  every schedule; with nothing active there is no timer.
- A schedule keeps its next due time and the due time of its last run.
  The clock stepped back under 24 hours never runs a due time twice; a
  last due time more than 24 hours ahead of the clock means the clock was
  wrong when it ran, and the next is computed from now.
- Missed due times make one run at most, however many: with `catch_up:
  once` (the default) for the latest, if it is less than 24 hours old;
  otherwise, or with `skip`, one `skipped { missed }` record. A due time
  noticed less than 60 s late is simply due.
- A run is recorded `making`, in the same write as the next due time,
  before anything is sent; a node stopped meanwhile finds it at start and
  marks it `interrupted`, never making it twice.
- At most 4 runs are made at once on a node, one per schedule; a slot is
  freed when the run has its outcome.

Startup also completes saved active and paused heartbeats whose targets
are archived or missing, as in Paseo 0.15.4's `sweepOrphanedSchedule`.
Waiting for a failed run would leave paused heartbeats visible indefinitely
and could create a misleading run during catch-up. The scheduler checks the
stored session and its archive mark. A record with a stopped process can
still be resumed. When a read fails, the scheduler logs it and keeps the
heartbeat. On confirmed loss the scheduler records the existing `TargetGone`
end reason, advances the revision and preserves the definition and history.
Existing end reasons and agent-owned cleanup retain their existing rules.
Clients get the result through `schedule.get` and `schedule.list` on the
protocols that already carry those calls.

**4. Who a run acts as.** The schedule's `defined_by` (whoever last wrote
its definition), rebuilt **as it is when the run comes**: the owner; a
device with its scopes now (revoked: the schedule ends); an agent whose
session is still live, with its grant. The run goes through the checks a
call of theirs would: the scope, ADR 0013's ownership and limits, ADR
0027's place rules. Updating a schedule makes the updater its definer, so
a device cannot leave the owner's name on a prompt it wrote.

Agents: at most 8 schedules per agent session; a heartbeat (a schedule
whose target is the agent's own session) is the one exception to "an
agent does not own its own session", for a prompt through its own queue.
Every schedule an agent made is deleted when its session ends, and at the
node's start; agents cannot run a schedule now (they would pump their own
heartbeat past its cadence). A delegated caller (`fleet.forward`) cannot
create or update a schedule: what it may do depends on the home's grant
and on an agent of another node, which cannot be rebuilt when the run
comes.

**5. What a run leaves.** A new session's run, by default, archives the
session (ADR 0026) once its first turn ends and nothing waits in its
queue (Paseo's `archiveOnFinish`): without it, every run of an hourly
schedule would leave one more agent running. `keep` leaves it live, and
the schedule's next run waits for it to end (agent-orchestrator's one live
session per automation). A scheduled session's agent is offered no
questions; a permission makes the run `waiting` until a person answers or
archives it, and the schedule's later runs skip meanwhile. Nothing
automatic (a scheduled prompt, a heartbeat, a notice) starts a session
whose last turn a person stopped (its board says `interrupted`): ADR
0024's rule, kept for prompts that come after the stop.

### Retaining the source of a scheduled reply

Paseo 0.15.4 stores its selected reply, final text or timeline fallback
in the run record (`schedule/service.ts`, `buildRunOutput`). A Vessel run
starts by recording only its outcome and session. Copying unclassified
model text into schedule history could retain an echoed credential or a
person's later input under the wider schedule-read permission.

Use the session actor's tracked prompt receipt to keep the exact session
and start/end event positions on the retained run row. This applies to a
new session whose own prompt began the followed turn and completed with
visible reply text. A steered turn, one that needs an answer, an unsuccessful
turn or a queued prompt yields no reference. Heartbeat delivery remains an
acknowledgment, with no attribution to a shared turn.

The scheduler writes the private span with the final outcome, keeps it
through archive updates and lets the existing newest-50 history trim it.
Existing run rows remain readable. Neither the schedule definition nor any
public run reply carries the span. A future reader must authorize the
original session and verify the stored boundaries, then project only
bounded visible reply text. The provenance stage added no text snapshot or read
capability. If that session's log is deleted, only the run result remains.

**6. The starter told.** `session.prompt { notify: true }`, asked by a
session's agent, tells that agent's own session about this prompt's turn,
exactly: the session's actor says which turn the prompt started (at once,
or when its queue entry starts). Each notice is a prompt queued into the
told session (never steered into a running turn), once per event: each
permission or question the turn asks (`needs_you`, at most 8), then its
end or the session's (`finished`, `ended`). The told session is always
the caller's own and the watched one descends from it, so notices only go
up the tree of who started whom, which has no cycle: notices alone never
wake two sessions in turn, and a loop needs an agent to prompt again each
time, as any agent loop does. Asked for, not automatic: an agent that will
call `wait_turn` anyway would pay for a second turn to read a report it
has. Bounded: 32 waiting per told session, 256 per node, 60 notices an
hour into one session.

**7. Saved prompts** live in the node's store, per project or for the
machine, with a `SessionSpec` saying what a session started from one runs
with. Not in a repository's file: a prompt steers an agent that may run
without asking, so a prompt the repository supplies would be someone
else's instructions in the sense ADR 0027 gives commands, and would need a
second approval flow. Agents may list them, not write them: a saved prompt
is later sent by a person who may not read it again.

## Why

- A walk over wall-clock minutes decides every daylight-saving edge by a
  rule we state and test, where a crate's rule would be another document
  to keep in step; the zone database is the one part not worth writing.
- Sleeping until the next due time is what a node at rest can afford (a
  node used 3 s of CPU in six hours; a 1 s ticker over every schedule
  would be most of it).
- One run for any number of missed times, and none for a day-old one,
  because a prompt written for nine o'clock is not wanted at nine the next
  evening, nor thirty times after a sleep.
- Rebuilding the definer at each run keeps ADR 0010's and 0013's promises
  in time: a revoked device stops acting, an agent's schedule dies with its
  session, and grants only shrink.
- Archiving after the first turn and offering no questions are what make
  a run unattended in fact, not only in name.
- Tying a notice to the turn a prompt started, through the actor that
  starts it, is the only way the report is about the right turn when the
  prompt was queued behind another.

## Consequences

- Protocol 11: the `automation` module, thirteen methods for schedules
  and saved prompts (the six for hooks are designed in ADR 0034 and not
  built), `PromptSession.notify`. Schema 12 (13 on the track's branch,
  renumbered at the join).
- `vessel-node` depends on `jiff` (bundled database; Unlicense or MIT);
  `vessel-cli` too, with `tz-system`, to name the zone the machine is in
  when `--tz` is left out.
- `vessel-session`'s actor reports which turn a delivered prompt started
  (a small addition to its delivery: a ticket per prompt).
- A wall-clock rule that differs from Cronie's for `*`-hour expressions in
  a fold; `every` is the alternative, and the ADR says so.
- RRULE, a new worktree per run, and the starter told across nodes are not
  built (the plan's "Not in this track").

## Amended at the join (2026-11-13, "Integration 3 (node)")

Where track D met the node join (pull requests, terminals) and track G
(added agents), and what its second review found:

- **Room for runs, in order** (decision 3). The scheduler hands out room
  itself: a run recorded `making` waits, keyed by its due time and its
  schedule, until one of the 4 slots is free and, for a run that starts a
  session, one of 8 first turns: at most 8 scheduled sessions are in
  their first turn and not waiting for a person at once, so a catch-up
  after a night off cannot start every schedule's session within seconds.
  The first waiting run that fits goes first (oldest due, then by id), so
  a prompt through a queue is not held behind sessions waiting for a
  turn. An asked run waits 30 s at most on the scheduler's clock, as due
  times are measured, then is recorded `failed` and answered
  `unavailable`. Track D's tasks each waited on a semaphore, whose order
  was the runtime's.
- **What a run leaves** (decision 5). A run's session is put away by the
  service's one archive path, which also ends the terminals and services
  beside it and the watch of its pull request (ADRs 0029 and 0031), as a
  person's archive does; a session that started but got no prompt is put
  away at once. A run is the definer's own `session.create` and prompt,
  so it opens no terminal, merge or approval they could not get
  directly; no run makes a worktree or runs setup or a script. A
  follower sees the run `Finished`, and the session's final status,
  before the archive mark is stored (the archive ends the session first,
  so "archived" always implies "ended"); it must not read `archived_at`
  at either, but wait for the mark (2026-11-14, the e2e test that did).
- **An agent's schedules** (decision 4). A make that waited while the
  agent's session ended is refused; ends the scheduler fell behind on are
  made up by checking every agent's schedule against its agent; a
  session started again (`session.resume`) deletes its last run's agent
  schedules before its new grant, so a heartbeat never outlives the run
  that set it. An agent's `every` is anchored by the node when it writes
  it, so rewriting the anchor cannot run a schedule at once. A person
  taking an agent's schedule over counts toward the people's bound.
- **Bounds the wire needed.** A spec kept with a schedule or a saved
  prompt is at most 16 KiB encoded, as the prompt beside it; an `after`
  the node does not know is refused, not stored (it would neither
  archive nor wait).
- **The starter told** (decision 6). A notice is a prompt the told agent
  reads as from a person, so the session's own words in it (its reply's
  end, what it asks, why its turn failed) go between tags whose name is
  random, as ADR 0034 fences a hook's body, with a line saying they are
  that session's output. Without randomness the words are left out. A
  notice's ticket names the turn by its number among those the actor
  started, so an interrupt whose cancelled turn's record arrives late is
  never reported as the prompt's own.
- **Added agents** (ADR 0032). A new session's spec names its agent by
  `HarnessRef`; a run whose added agent was removed fails `not_found`, one
  whose secret is missing or (one of the four) is being installed fails
  `conflict`, and the schedule goes on.

## Read-only previews and machine zone (2026-11-13, N3, protocol 13)

A preview calls the existing `Due` calculation on the node. Duplicating it
in a client was rejected: the database and DST policy could diverge. The
reply includes the effective cadence, with the interval anchor filled at
one clock reading, so create/update can preserve it. A historical preview
is about that cursor; saving later still schedules only future instants.

Four blocking workers at most, admitted before enqueueing, hold permits
until they exit even if the caller disconnects or cancels. Ten requested
runs at most, eight years per search, no partial result on failure.
Read scope suffices because nothing is saved or started. The optional typed
error detail distinguishes zone, cadence, time-range and no-match failures.

`NodeInfo.timezone` is a best-effort startup observation from jiff's
`try_system` with `tz-system` (Unix system configuration and Windows system
zone mapping). A zone without an IANA name or a detection failure is absent;
there is no UTC fallback. This does not modify the system's settings. The
bundled IANA database still determines all schedule calculations. Testing
Windows system detection itself requires a Windows runner; it is not
claimed from Linux. Older handshakes and node.info replies omit the field.

Preview time inputs are checked against jiff's `Timestamp::MIN` and `MAX`,
including subsecond validity. These bounds reserve room for every legal
UTC offset, so the first and last civil days of the extreme years are not
all supported instants. A request outside those bounds is `time_out_of_range`;
a search with no remaining cron instant is `no_future_run`. Neither returns
a partial run list.


### Definition edits after completion (F1 source amendment, 2026-11-15)

Pinned Paseo0.15.4 schedule/service.ts458–509 preserves completed status while
updating a definition; its schedule-row.tsx209–250 still opens that form.
The schedule actor therefore admits updates of known Ended records separately
from pause/resume/run admission. It retains the exact end reason/time, even
when a new run cap is below the historical count. Unknown states/end reasons stay refused.
The original ownership, forwarded-call restrictions, revision comparison,
serialization and storage path are unchanged. This requires no wire/schema
change. Source tests and narrow/V3 evidence are recorded in wp-F1-node; this
amendment itself does not claim a gate or reactivation behavior.

On `vessel schedule edit SELECTOR`, omitting `--name` preserves the
saved name and an explicit blank value clears it. The CLI resolves the
selector on the selected node and sends the merged definition with its
observed revision. The ordinary update already carries an optional
name, so clearing it uses the same wire and stale edit check. The CLI
continues to display a dash for an unnamed schedule.

### Heartbeat cadence edits preserve the owner (TRACKER 839)

Paseo calls every existing-session target a Heartbeat (`schedule-format.ts`
31–33) and its edit updates the cadence (`schedule-form-sheet.tsx` 316–324,
406). Vessel's run identity and agent-session cleanup depend on the
stored `defined_by`. Reusing the whole-definition edit for this control
would transfer ownership to the person who saves and alter cleanup.

`schedule.update_cadence` carries the schedule ID, checked revision and
typed cadence. It uses the existing direct-update authority and Operate
scope. The service checks the stored session as a prompt target. The
scheduler checks the revision again because another definition could
have changed the target while that read was in flight. The same actor
transaction settles cadence and persists the result. The owner, target,
prompt, run history, limit, expiry and catch-up stay with the saved record.
The method landed pending at protocol 47. Its activation assigned
`HEARTBEAT_CADENCE_PROTOCOL` 48 at its node-line merge.
A client offers the editor when the exact peer negotiates that version.

## Structured CLI history

`vessel schedule logs SELECTOR --json` and
`vessel schedule runs SELECTOR --json` print the newest-first array of
typed run records already returned by `schedule.runs`. This brings the
pinned Paseo CLI's structured log use case to the existing read-only
Vessel command. Scripts can use the run number, due and start times,
trigger, session ID and outcome without parsing human descriptions.
The shared CLI formatter serializes the node's record directly so
cancellation, failure details and archive disposition keep their
existing meanings. A successful empty history prints `[]`. A refused
history read exits with an error before writing stdout. The ordinary
text command retains the established output. No node call or output
capture is added.

## Amendment for TRACKER 838, per-run workspace isolation

- **Intent.** A new-session schedule can explicitly provision a fresh
  workspace per run. Local keeps the source files and gets its own workspace
  identity. Worktree gets its own managed checkout. A heartbeat still uses the
  existing session's queue.
- **Placement and ownership.** The saved typed project root supplies the source.
  At each run the node checks the current definer's normal create permissions,
  the project, available Git and the existing branch/setup policy. A retained
  run binding records the schedule, run number, exact workspace and session
  IDs, and Archive or Keep before provision or launch. The shared workspace
  producer reserves backing, publishes the descriptor, and claims explicit
  membership before launching through the normal session service. See ADR 0082.
- **Settlement.** Binding retention is independent of schedule deletion and
  bounded history. The node recovers by exact receipts before the scheduler
  starts. A new runtime's empty actor table does not establish that a
  previous process exited. A missing join receipt keeps its reservation and
  run binding for reconciliation. It never replays a prompt or checkout.
  Archive follows that run's captured policy. Keep allows a later isolated run
  after the first turn finishes, even when the prior session remains live.
  Existing definitions carry their prior placement and Keep behavior.
  An isolated Keep retains its bounded run receipt. A person's Archive
  mark on that exact session atomically records the release request.
  The existing automatic workspace archive resumes from that request,
  including across a restart and after the schedule history is trimmed.
- **Archive result.** A typed disposition accompanies the turn result.
  Automatic archive defers while the scheduled session has accepted work, or
  another member remains live. The node retries from registry/member activity.
  An unsafe or unconfirmed backing is retained for inspection.
- **Compatibility.** The optional isolation field is guarded at every hop by
  `SCHEDULE_ISOLATION_PROTOCOL`. Pending means no producer request is admitted.
  Replies omit the field and the archive disposition for older peers. A
  revisioned edit of an isolated definition must include an explicit known
  policy, preventing an older whole-definition save from discarding it.
  The activation drafts protocol 50 for the page consumer. Integration
  assigns the number in merge order. Store schema 26 appends the lifecycle
  receipts after the startup recovery migration.

These choices keep the same authority for interactive and unattended execution.
A shared directory cannot establish ownership of an actor, and client-created
backing would make unattended execution depend on a connected editor.

## Retained scheduled replies

`vessel schedule logs` and the schedule run-details views can show an
independently retained assistant reply. It comes from the session actor's
exact prompt receipt for both a new session and an existing session. For a
queued heartbeat the receipt follows its queue entry. Its original prompt
must also match the start event, since someone may edit a waiting entry.
Capture ends at that turn's successful end and never searches for the last
message in the session. Heartbeat delivery still reports Started or Queued
right away. Its output follow waits for at most an hour.

We retain at most 4,096 UTF-8 bytes with the run's original definer and turn
markers. Withhold the whole reply when a transcript gap, joined input,
permission, tool activity, control text, excessive size, or a credential
check makes it unsuitable. The check compares the complete reply against
configured fleet credential values and the node token, including escaped
forms, and also rejects credential-shaped text from other sources. This
filter is conservative. An opaque secret unknown to the node may lack any
recognizable marker. Provider thinking, tool payloads, user messages and
arbitrary transcript text are outside the output stream. The original
session keeps its normal history and access rules.

The scheduler writes the checked reply and result in the same retained run
record. Session deletion leaves that record alone. Existing schedule deletion
and run trimming remove the output with the record, and a late write cannot
recreate a trimmed run. The old metadata replies carry no output. The
selected host checks `output_for` before reading and serves the text only to
its owner or the exact defining paired device with read scope. Delegated and
agent credentials cannot request it. The browser and native views discard
the reply when their original admission retires. There is no backfill of
older runs or interrupted in-memory capture after a restart.

The output request has an independently negotiated floor. Existing SDK/history
clients and older peers keep their metadata-only request. The writer sets
`SCHEDULE_RUN_OUTPUT_PROTOCOL` and regenerates web declarations for activation.
