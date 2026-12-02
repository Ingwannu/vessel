# ADR 0127 · Native restart recovery settings

## Context

The native part of TRACKER 28 exposes the already shipped protocol 49
restart recovery policy. Paseo 0.15.4's `restart-recovery-card.tsx`
shows a confirmed switch and an outline Edit action after the system
prompt card. Edit is available while recovery is on. The resume prompt
sheet has Cancel and Save. The Vessel page adds a read-back when writing
Off saves the policy but its cleanup fails.

## Decision Log

- **Purpose.** Let a person configure automatic continuation for the
  selected machine and see the confirmed policy after a refusal or
  failure to apply the complete change.
- **Existing assets and constraints.** The node owns policy, shutdown
  capture and startup admission. Its typed settings read, partial patch,
  default prompt and validation are already shared with the page and
  CLI. The native Agents page owns the selected connection and operation
  tickets. Supporting peers may omit the wire field for default Off.
- **Alternatives.** Using the ordinary settings read would confuse an
  older peer's omitted field with confirmed default Off. Sending a
  full-policy replacement would overwrite the other field if it changed
  on the node. Optimistically reverting a failed Off would misrepresent
  the setting if writing succeeded before cleanup failed.
- **Choice.** Link issues the protocol-gated explicit read over the same
  selected-connection fence. The card appears once that read succeeds.
  A toggle patch contains only `enabled`; an editor patch contains only
  the validated `prompt`. Link issues one bounded read-back when a
  submitted write fails, on the original admission. The guarded receipt
  carries both the original failure and any confirmed policy from the
  refresh.
- **Why.** Pending controls hold the last confirmed policy. A successful
  save closes the editor. A refusal keeps the draft and shows localized
  feedback while applying any observed policy. If read-back fails, the
  last confirmed state remains visible with the original failure.
  Drafts match the exact confirmed text and reject blank or ill-formed
  input before writing. The selected connection and ticket prevent a late
  receipt from affecting another visit or machine.
- **Trade-offs and effects.** Native reuses the Agents multiline field
  and 520-point adaptive dialog. Help uses the native hover tooltip and
  a clickable popover that becomes a compact sheet. Actor replies and
  remote error text use existing safe projections. The bounded read-back
  can extend the wait after a refusal. No runtime, persistence, wire,
  or web changes are needed.

## Verification

Run the native View and Link settings tests with synthetic input. The
framed producer fixture must show a flagged read, independent prompt
and enable patches, and one flagged read-back after a failed Off. Verify
that an error with confirmed Off leaves Edit disabled and the failure
visible. Check a failed prompt write with both successful and failed
read-back, unchanged and whitespace-only drafts, and dismissal while
pending.

Capture the separate card, help and open editor against exact-build
protocol-49 fake nodes. Check both themes and languages at desktop and
compact widths, and the 800×600 transient layouts at scales 1 and 1.5.
Use the existing isolated fake-fleet pairing and check only synthetic
saved values under the fixture node account. The native, WASM and capture
gates run on the managed build workflow. Restarting production machines or
exercising real agents is outside this UI verification.
