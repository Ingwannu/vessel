// One row carries its host all the way to an action. Ids are local to a
// node, and a late-updating machine must leave the others available.
import type { NodeKey } from "../../wire/bridge";
import type { SessionInfo } from "../../wire/proto";
import { editableHeartbeat } from "./heartbeat";
import type { ScheduleReads } from "./machine-schedules";
import {
  bucket,
  scheduleStatus,
  type ScheduleBucket,
  type ScheduleRow,
  type ScheduleStatus,
} from "./rows";

export interface ScheduleListView {
  phase: "loading" | "failed" | "ready";
  rows: readonly ScheduleRow[];
  errors: readonly { node: NodeKey; reason: string }[];
}

export function aggregate(state: ScheduleReads): ScheduleListView {
  const rows: ScheduleRow[] = [];
  const errors: { node: NodeKey; reason: string }[] = [];
  let waiting = state.book === null && state.bookError === null;
  let successes = 0;
  for (const [node, machine] of state.machines) {
    switch (machine.read.kind) {
      case "offline":
        break;
      case "failed":
        errors.push({ node, reason: machine.read.reason });
        break;
      case "loading":
        waiting = true;
        break;
      case "ready":
        successes += 1;
        for (const info of machine.read.schedules) {
          const pending = machine.pending.get(info.id);
          if (pending === "delete") continue;
          const row: ScheduleRow = {
            node,
            info,
            generation: machine.generation,
          };
          if (pending !== undefined) row.pending = pending;
          if (machine.heartbeatGrant === true && editableHeartbeat(info))
            row.heartbeatRoute = machine.generation;
          rows.push(row);
        }
        break;
    }
  }
  rows.sort((a, b) => {
    const dates = Date.parse(b.info.created_at) - Date.parse(a.info.created_at);
    if (Number.isFinite(dates) && dates !== 0) return dates;
    const hosts = a.node.localeCompare(b.node);
    return hosts === 0 ? a.info.id.localeCompare(b.info.id) : hosts;
  });
  const failed =
    state.bookError !== null || (errors.length > 0 && successes === 0);
  const phase =
    rows.length === 0 && waiting ? "loading" : failed ? "failed" : "ready";
  return { phase, rows, errors };
}

export function visibleRows(
  rows: readonly ScheduleRow[],
  host: NodeKey | null,
  status: ScheduleBucket,
  now: number,
  directory: (node: NodeKey) => readonly SessionInfo[] | undefined,
): {
  row: ScheduleRow;
  state: ScheduleStatus;
  sessions: readonly SessionInfo[] | undefined;
}[] {
  return rows.flatMap((row) => {
    if (host !== null && row.node !== host) return [];
    const sessions = directory(row.node);
    const state = scheduleStatus(row.info, now, sessions, row.pending);
    return bucket(state) === status ? [{ row, state, sessions }] : [];
  });
}
