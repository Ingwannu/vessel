# Session state buckets in the status sidebar

F-A2 covers the five buckets exposed to people reading session state. Paseo 0.15.4 at `1c00b365c9e0b74c1580eba33d905d693125ae21` derives them in `packages/protocol/src/agent-state-bucket.ts`. It displays Needs input, Failed, Ready to review, Working, and Done in that order in `packages/app/src/utils/sidebar-agent-state.ts`. The collapsed project badge gives active work priority over review. List sorting puts pending input, failure, active work, and initialization ahead of the remaining lifecycle states.

## Decision

Reuse the existing Rust session snapshots and the durable Inbox rollup from ADR 0089. The rollup knows whether a request is pending after it has been seen, whether a failure is still current, and whether attention remains unseen. Session activity supplies active work. Forge presentation can describe a failing check or requested review when the provider is idle. Combining these sources keeps those board reasons separate from provider lifecycle.

Authenticated `session.list` and `session.get` add an optional `state_bucket` from the local Inbox projection. The read uses one transaction and accepts facts only at the session's observed event cursor. Neither a new session-table field nor a second cache is needed. Desktop and web receive updates through their ordinary fleet reads. They use their existing card cues when a peer cannot provide the new projection. Any explicit `vessel sessions --status-priority` request requires a known bucket for every row and reports when the selected node cannot supply it. Its default newest-first list stays available.

Reuse the review-first order from staged Inbox commit `b3b664bbeb2898b6342ef6b9138a40a6031453f8` in the already reachable native and web Display → Status lists. The same groups drive numbered and relative shortcuts. The project aggregate continues to use urgency order. There is no separate UI transport, and the full staged Inbox screen is unnecessary for this status-list flow.

## Compatibility and verification

The optional reply field uses the already assigned protocol 47 Inbox threshold. Readers default absent fields to unknown. The node omits it on older replies, including the existing nested reply projection path. Rust and its generated TypeScript declaration travel together. There is no new protocol number, state migration, or deploy step for this slice.

Evaluate the root e2e Inbox transition and restart stories, the wire compatibility test, the normal CLI fixture, the native sidebar render and shortcut tests, and the page unit/browser tests in the combined gate. They cover permission precedence, failures after Seen, clean work and readiness, stage changes, the two orders, older peers, and host-specific identity.
