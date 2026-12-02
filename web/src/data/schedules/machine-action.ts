import type { Bridge } from "../../bridge/client";
import type { NodeKey } from "../../wire/bridge";
import type { ScheduleId, ScheduleInfo } from "../../wire/proto";
import type { ScheduleAction } from "./rows";

/** The controller has already checked the exact row and owns reconciliation. */
export async function writeScheduleAction(
  bridge: Pick<Bridge, "call">,
  node: NodeKey,
  schedule: ScheduleId,
  action: ScheduleAction,
): Promise<{ replace?: ScheduleInfo; deleted?: true }> {
  switch (action) {
    case "pause":
      return {
        replace: await bridge.call(node, "schedule.pause", { schedule }),
      };
    case "resume":
      return {
        replace: await bridge.call(node, "schedule.resume", { schedule }),
      };
    case "run":
      await bridge.call(node, "schedule.run", { schedule });
      return {};
    case "delete":
      await bridge.call(node, "schedule.delete", { schedule });
      return { deleted: true };
  }
}
