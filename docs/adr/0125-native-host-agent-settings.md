# ADR 0125 · Native host Agents controls at protocol 49

## Context

TRACKER 848 covers two separate cards in Settings › Agents. Paseo 0.15.4's
`screens/settings/host-page.tsx` puts tools first and the append prompt
editor before idle cleanup. The Vessel page is the contract for available
controls, write receipts and private text. The receiving node exposes
both at protocol 49. This package covers Vessel tools and the append
prompt. Restart recovery has a node and page consumer and is separate
from the two cards in this assignment.

## Decision Log

- **Purpose.** Let a person control tools on future launches and the
  supplement on future Codex app-server launches for the selected machine.
- **Existing implementation and constraint.** Agents has an ordinary
  settings read, a confirmed idle-release switch and a bilingual native
  kit. The settings read discloses capabilities to Read devices. Reading
  the saved text and either write require Admin.
- **Alternatives.** A second native settings loader would duplicate the
  host read and its lifetime. Preloading the private prompt with that
  read would make the editor retain privileged content during ordinary
  visits. Its launch accessor would trim characters that Reset must restore.
- **Choice.** Extend the existing Agents settings adapter. The view uses
  the advertised fields and negotiated thresholds. Link uses the shared
  selected-connection guard and one typed RPC per operation. The app adds
  the existing switch, outline button, multiline input and adaptive
  dialog. The exact bounded prompt is projected from its canonical string
  serialization into the editor. The typed patch uses that same wire
  type's validation.
- **Why.** Idle and tools can complete in either order and each receipt
  commits only its own displayed value. Tools moves only on confirmation.
  Prompt text is fetched on Edit, so an ordinary read never fetches it.
  Admission and tickets jointly reject stale replies. Changing the
  machine, reconnecting or leaving the page drops the draft. Reset restores
  the text from that Edit. A confirmed save closes the editor, and a
  refused save leaves the text editable. Blank is an explicit clear.
- **Trade-offs and effects.** The native shell uses Vessel's 520-point
  dialog and expanded form textarea, with a bottom sheet at compact width.
  The browser skeleton becomes a localized reading message. Errors use
  local copy derived from the failure code because a remote error may echo
  the prompt. The exact-string projection makes a bounded copy at Edit
  and preserves the existing protocol, root and web code. The new cards
  are hidden when the required protocol or advertised fields are absent.

## Verification

The native workspace gate is the build and test entry point. View tests
cover old peers, missing capabilities, out-of-order independent receipts,
exact Reset, UTF-8 byte limits, explicit clear and failed-save
retry. Link tests use the existing framed peer to check requests, response
redaction and a retired private receipt. Run the native gate on the same
commit used for the capture export.

For visual verification, use an isolated `spikes/native/scripts/fleet.sh`
fleet and the protocol 49 binaries from that export. Use two test machines
with different tool positions and synthetic prompt text. Check the Agents
page and open editor in English and Korean, light and dark, at desktop and
compact widths. At 800×600 check that the editor and actions remain usable
at scale 1 and 1.5. Confirm tool writes by rereading the same machine.
For the prompt, verify read-on-Edit, Reset, Save, clear and reopen against
the node. A Read device should get a safe refusal and switching machines
should drop any visible draft. Use a separate authenticated Xvfb display
and pair through the existing fixture's pipe.
