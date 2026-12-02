// The ordinary browser route keeps the real bridge, preferences, and book.
// Intercept only the synthetic account reports before they leave the page.
import type { Page } from "@playwright/test";

import { fixtureId } from "../src/testing/ids";
import type {
  SourceReportEntry,
  UsageReports,
  UsageWindow,
} from "../src/wire/proto";

const AT = "2026-11-30T00:00:00Z";
export const ALPHA_REPORT = fixtureId("UsageReportId", "alpha:fixture");

function windowOf(id: string, used: number): UsageWindow {
  return {
    id,
    label: id,
    short_label: null,
    summary: "included",
    used,
    remaining: null,
    resets_at: null,
    runs_out_at: null,
    shortfall: null,
    tone: null,
  };
}

function report(
  source: string,
  label: string,
  windows: UsageWindow[],
): SourceReportEntry {
  return {
    id: fixtureId("UsageReportId", `${source}:fixture`),
    source: fixtureId("UsageSourceId", source),
    account: fixtureId("UsageAccountKey", "fixture"),
    source_label: label,
    account_label: null,
    builtin: null,
    saved_login: null,
    state: {
      state: "available",
      observed: {
        at: AT,
        report: {
          completeness: "complete",
          plan: null,
          windows,
          balances: [],
          details: [],
        },
      },
    },
  };
}

function reportsOf(weekly: number): UsageReports {
  return {
    at: AT,
    policy: "on",
    cost_visibility: "withheld",
    sources: [
      {
        id: fixtureId("UsageSourceId", "gamma"),
        label: "Fixture hidden by host",
        builtin: null,
        disclosure: { version: 2, store: "cursor", recipient: "cursor" },
        consent: { kind: "off" },
        availability: "source_off",
      },
    ],
    reports: [
      report("gamma", "Fixture hidden by host", [windowOf("weekly", 99)]),
      report("beta", "Fixture Beta", [windowOf("weekly", 86)]),
      report("alpha", "Fixture Alpha", [
        windowOf("weekly", weekly),
        windowOf("five-hour", 20),
      ]),
    ],
    source_failures: [],
  };
}

function accountRead(
  raw: string,
): { id: number; cachedMachine: boolean } | null {
  const frame: unknown = JSON.parse(raw);
  if (
    typeof frame !== "object" ||
    frame === null ||
    !("type" in frame) ||
    frame.type !== "call" ||
    !("id" in frame) ||
    typeof frame.id !== "number" ||
    !("call" in frame) ||
    typeof frame.call !== "object" ||
    frame.call === null ||
    !("method" in frame.call) ||
    frame.call.method !== "usage.reports"
  )
    return null;
  const params = "params" in frame.call ? frame.call.params : null;
  return {
    id: frame.id,
    cachedMachine:
      typeof params === "object" &&
      params !== null &&
      "refresh" in params &&
      params.refresh === "cached" &&
      "scope" in params &&
      typeof params.scope === "object" &&
      params.scope !== null &&
      "kind" in params.scope &&
      params.scope.kind === "machine",
  };
}

interface SidebarUsageCache {
  reads: readonly boolean[];
  setWeekly: (value: number) => void;
}

export async function installSidebarUsageCache(
  page: Page,
): Promise<SidebarUsageCache> {
  let weekly = 31;
  const reads: boolean[] = [];
  await page.routeWebSocket(/\/api\/ws$/, (socket) => {
    const server = socket.connectToServer();
    socket.onMessage((message) => {
      const read = accountRead(message.toString());
      if (read === null) {
        server.send(message);
        return;
      }
      reads.push(read.cachedMachine);
      socket.send(
        JSON.stringify({
          type: "reply",
          id: read.id,
          outcome: {
            ok: { method: "usage.reports", result: reportsOf(weekly) },
          },
        }),
      );
    });
  });
  return {
    reads,
    setWeekly(value: number) {
      weekly = value;
    },
  };
}
