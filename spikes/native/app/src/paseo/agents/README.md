# Paseo workspace conversations

The Agents page observes the shell's selected workspace on its authenticated host. The daemon's workspace ID determines placement. Older agent snapshots without that field use their exact working directory. The shared selection keeps an agent ID received from a desktop link or a newly acknowledged create operation while the directory starts up. Each mounted host retains a composer for every opened agent so drafts and in-flight receipts follow the original target. Generation-stamped directory updates drive composer activity, including queued messages for agents whose timeline is currently hidden.

## Decision log

- **Purpose** — Open and follow an original-host Paseo conversation from a native workspace.
- **Constraints** — Paseo history uses projected ranges, opaque epochs, and server-issued subscription IDs. The GPUI renderer runs on its own executor. The same agent ID can exist on multiple hosts.
- **Options considered** — Convert Paseo events into Rust-node session records, duplicate the TypeScript projection in the client, or read projected pages from the daemon.
- **Decision** — Use the selected host's Tokio transport and typed JSON codecs. A host-wide directory observation feeds the shared GPUI selection and retained composers. A separate owned subscription for the selected timeline triggers coalesced cursor reads of the daemon's actual projection. The existing virtual list and Markdown renderer present those records.
- **Rationale** — A live tool result or message chunk can extend an earlier projected row. Applying the same ordered rows used by history keeps history and live output consistent. The observation is acquired before fetching history, so an event emitted during the read triggers another cursor read. Connection generation and subscription ID guard the old and new owners during navigation and reconnect.
- **Tradeoffs** — Live rendering uses a bounded number of extra round trips after bursts. Cursor resets replace the loaded window with a fresh daemon tail. Very old history loads explicitly in pages. Specialized permission, question, plugin, and tool detail controls are outside this slice.

## Integrated verification

In the writer's combined gate, open the workspace containing a saved session on the isolated Vessel 1 daemon. Open its agent and confirm that its stored timeline appears. Load earlier history and verify that ordering and the current reading position survive. Send through the dummy provider and verify the user turn and reply appear once. Disconnect while a message is being projected and check that reconnect restores from the old cursor. Exercise timeline epoch replacement and rapid switching between agents. Repeat on a routed host and confirm that a matching ID on another host receives no observation or send.
