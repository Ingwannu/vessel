// One chat's monitor list. The ordinary read seeds a bounded server wait,
// which returns a fresh list when the visible rows change.

import type { Fleet } from "./fleet";
import { attempt, type Outcome } from "./outcome";
import { halted, pause, quiet } from "./workspace/pace";
import type { NodeKey } from "../wire/bridge";
import {
  CHANGE_REQUEST_WATCH_PROTOCOL,
  type BackgroundMonitor,
  type BackgroundWork,
  type ChangeWatchId,
  type ProtocolVersion,
  type SessionId,
  type WatchStopped,
} from "../wire/proto";

export function canFollowBackgroundWork(
  protocol: ProtocolVersion,
  needed: ProtocolVersion | null = CHANGE_REQUEST_WATCH_PROTOCOL,
): boolean {
  return needed !== null && protocol >= needed;
}

export function readBackgroundWork(
  fleet: Fleet,
  node: NodeKey,
  session: SessionId,
  known: BackgroundMonitor[] | null,
): Promise<Outcome<BackgroundWork>> {
  return attempt(() =>
    fleet.bridge.call(node, "session.background_work", {
      session,
      ...(known === null ? {} : { known }),
    }),
  );
}

export function stopBackgroundWork(
  fleet: Fleet,
  node: NodeKey,
  session: SessionId,
  watch: ChangeWatchId,
): Promise<Outcome<WatchStopped>> {
  return attempt(() =>
    fleet.bridge.call(node, "session.background_stop", { session, watch }),
  );
}

function sameRows(first: BackgroundMonitor[], second: BackgroundMonitor[]) {
  return (
    first.length === second.length &&
    first.every((row, index) => {
      const other = second[index];
      return (
        row.watch === other?.watch &&
        row.url === other.url &&
        row.started_at === other.started_at &&
        row.stale === other.stale
      );
    })
  );
}

export async function followBackgroundWork(
  read: (known: BackgroundMonitor[] | null) => Promise<Outcome<BackgroundWork>>,
  publish: (result: Outcome<BackgroundWork>) => void,
  signal: AbortSignal,
): Promise<void> {
  let known: BackgroundMonitor[] | null = null;
  while (!halted(signal)) {
    const started = performance.now();
    const result = await read(known);
    if (halted(signal)) return;
    if (!result.ok) {
      known = null;
      publish(result);
      await pause(5000, signal);
    } else if (known !== null && sameRows(known, result.value.monitors)) {
      await quiet(started, signal);
    } else {
      known = result.value.monitors;
      publish(result);
    }
  }
}
