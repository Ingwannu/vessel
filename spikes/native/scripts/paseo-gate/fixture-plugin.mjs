// Served by the real daemon's trusted local plugin loader. Both entries are
// deterministic and require no renderer bundle, network, or account credentials.
import { existsSync } from "node:fs";
import { z } from "zod";

export default function contribute(server) {
  console.info("Gate Plugin Startup");
  server.registerUsageSource({
    id: "gate-meter",
    label: "Gate Meter",
    input: z.object({ meter: z.enum(["primary", "secondary"]) }),
    discover: async () => [
      { key: "primary", label: "Primary Meter", input: { meter: "primary" } },
      { key: "secondary", label: "Secondary Meter", input: { meter: "secondary" } },
    ],
    fetch: async ({ meter }) => {
      const changed = existsSync(__GATE_USAGE_REFRESH_MARKER__);
      const usedPct = meter === "primary" ? (changed ? 29 : 23) : (changed ? 41 : 37);
      return {
        status: "available",
        windows: [{ id: "gate-window", label: "Session", usedPct }],
      };
    },
  });
  return server.addHook("agent.turn.after", async ({ agent, outcome }) => {
    if (outcome.kind !== "failed" || agent.title !== "Gate Dialogue") return;
    await server.notifications.send({
      title: "Gate Alert",
      body: "Gate Delivery",
      key: "gate-synthetic-turn",
      open: { type: "agent", agentId: agent.id },
    });
  });
}
