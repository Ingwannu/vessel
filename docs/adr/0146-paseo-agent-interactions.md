# 0146. Bind Paseo permission and stop controls to the displayed agent

## Context

Paseo lists outstanding permissions and the active turn in authenticated
agent snapshots. Permission replies use the provider's original request
ID. Stop uses the daemon's ordinary correlated cancellation RPC. The
native composer persists across selection changes, so an action listener
can outlive the presentation that authorized its action.

## Decision

The timeline publishes the selected agent's interaction snapshot with the
transport generation. It revokes the former presentation synchronously
when host, workspace, agent, or connection authority changes. Every card
callback captures that presentation and validates it before scheduling a
write. Clearing a presentation keeps the chat draft. The original
composer retains its pending action through a selection change, so
returning to the same request cannot generate a second response. A new
snapshot installs new callbacks and only reuses an answer editor when the
complete request is equal.

Use every provider-supplied permission action in its original order and
send its action ID verbatim. A request without actions uses the reference
client's accept and reject IDs. Render provider details as text so the
user can review the request before choosing. Question replies use the
provider's answer keys and preserve all original input fields. The form
reuses the Kit's ordinary editors and always-masked input for secret
questions. Choosing Decline sends a deny response. Only the footer commits
answers.

The permission list can use up to 192 points of the composer. That space
keeps a short plan and its decision row together while leaving room for
the chat editor and timeline. Longer requests and multiple cards scroll
inside the list. Cards keep their natural height so GPUI includes their
fields and actions when it measures the scrollable area.

Wait for the original generation's ownerless permission acknowledgement
with the exact agent, request, behavior and action ID. A subscribed
observation can originate from another client. Stop uses the reference
`cancel_agent_request` RPC and validates the returned agent ID and error.
The native action captures the displayed turn, so an old listener cannot
stop a newly displayed turn. The daemon's cancel RPC operates on the
agent's current foreground run and carries no turn ID. The acknowledgement
therefore confirms the daemon's cancellation request outcome. The live
snapshot remains authoritative for which turn is present.

## Alternatives and effects

Reading the selected agent at send completion, using labels to infer
permission scopes, or replacing the permission request ID with another
correlation ID risks applying a different decision or missing the
original request. Reusing snapshots from the existing timeline feed
avoids a second subscription and keeps request admission tied to the
original client's authority. An uncertain reply stays visible with its
status while the exact request remains pending. No automatic replay
occurs.

The optional isolated desktop integration scenario drives real question,
approve, decline and stop controls with the mock provider. It observes
exact permission responses from a separate fixture client and confirms
the daemon's stopped state after the desktop acknowledgement. R1's 17
flow baseline keeps its existing runner contract.
