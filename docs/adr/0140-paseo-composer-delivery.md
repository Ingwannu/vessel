# 0140. Bind a desktop prompt to its original Paseo agent

## Context

The native desktop talks to the Vessel 1.0 Paseo daemon. A human send can
outlive agent selection, an active turn, or a WebSocket. The daemon
correlates each RPC by request ID and uses the agent ID, message ID, and
payload fingerprint for durable delivery receipts. A reconnect can leave
an earlier receipt pending after the provider has seen the prompt.

The Rust-node composer already supplies the native editing engine, file
naming and MIME rules. Its transport, draft persistence and file protocol
belong to the Rust node. Paseo uses an unqualified agent ID on a connection
authenticated to its original daemon, and uses a separate binary protocol
for ordinary file uploads.

## Decision

The timeline retains one GPUI composer entity per original daemon and
agent pair, and publishes activity from its directory subscription with the
generation that supplied it. The entity reuses the Kit text field, keyboard
handling, card and buttons. A busy agent can take one local queued draft.
The queue drains on a fresh ready event and dispatches with steer, so a turn
that starts before the RPC arrives can continue. The user can cancel a
waiting queue and edit the draft again.

The Link composer uploads selected non-inline files on the admitted
connection, then prepares one immutable message with a UUID. The daemon
receives inline base64 for small supported images and its returned
`uploaded_file` references for other attachments. Attachment intake is
limited to eight items and 50 MiB per draft. This bounds retained desktop
memory and caps the inline frame at eight 2 MiB inputs plus base64 overhead.
The existing binary frame format keeps ordinary files in bounded chunks.

The editor holds the submitted draft until a response. A validated receipt
clears it. A failed preparation leaves it editable because no prompt was
sent. An uncertain or refused send keeps the exact prepared body and UUID
for a manual retry on the same daemon, including its upload references. A
new RPC request ID still distinguishes the response. The timeline renders
the authoritative turn.

## Alternatives and effects

Sending against the current selection at completion could redirect a
prompt. Retaining editor and submission by the original IDs keeps a file
picker, a queued prompt and a late receipt with their intended destination.
Reissuing automatically on reconnect, minting a new message ID on retry, or
reuploading the same file before retry would undermine the server's receipt
checks. Showing an optimistic row would need a second reconciliation path
against the daemon timeline.

The desktop holds queued and failed drafts in window memory. Each agent
gets one pending draft and retries preserve its body. Once a refusal is
shown, the user can retry that exact prompt or discard it. Local drafts,
queue edit/multiplicity, paste formats outside the Kit's supported images,
provider-specific controls and attachment previews are future parity work.
