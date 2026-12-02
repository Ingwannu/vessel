# Retry a partial schedule list failure

Paseo 0.15.4 keeps successful hosts' rows beside per-host read errors in
`packages/app/src/screens/schedules-screen.tsx`. The query key in
`packages/app/src/hooks/use-schedules.ts` includes connection status, so
reconnecting refreshes the aggregate. Vessel already preserves rows,
uses the matching live admission for each read, and refreshes when an
admission changes.

The warning in Vessel now offers **Try again** when a visible host has a
retryable read error. A timeout can leave the connection online, so the
user can recover from the same list without waiting for a reconnect. The
partial and total failure views use the same existing retry action. That
action queues failed reads through the bounded schedule page and Link.
Healthy rows stay usable while the retry runs.

The App fixture uses two synthetic admissions and clicks the real
warning action. It checks that only the failed read is dispatched and
that settling the read clears the warning while leaving the healthy
row intact.
