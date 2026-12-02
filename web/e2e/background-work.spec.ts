// The structured chat and its turn lifecycle use the fixture node. Only the
// monitors are supplied by this synthetic bridge to control reply ordering.
import { expect, type Page, test } from "@playwright/test";

import { canFollowBackgroundWork } from "../src/data/background-work";
import { fixtureId } from "../src/testing/ids";
import type { BackgroundMonitor } from "../src/wire/proto";
import { startSession, timeline } from "./kit";
import { openUi } from "./open";

const first: BackgroundMonitor = {
  watch: fixtureId("ChangeWatchId", "00000000-0000-4000-8000-000000000001"),
  url: "https://github.com/example/project/pull/15",
  started_at: "2026-11-30T00:00:00Z",
  stale: false,
};
const second: BackgroundMonitor = {
  ...first,
  watch: fixtureId("ChangeWatchId", "00000000-0000-4000-8000-000000000002"),
  url: "https://github.com/example/project/pull/16",
};

function member(value: unknown, key: string): unknown {
  return typeof value === "object" && value !== null && key in value
    ? Reflect.get(value, key)
    : undefined;
}

async function monitorBridge(page: Page) {
  const lists = new Map<unknown, BackgroundMonitor[]>();
  const stops: unknown[] = [];
  const pending: ((rows: BackgroundMonitor[]) => void)[] = [];
  await page.routeWebSocket(/\/api\/ws$/, (socket) => {
    const server = socket.connectToServer();
    socket.onMessage((packet) => {
      const frame: unknown = JSON.parse(packet.toString());
      const call = member(frame, "call");
      const params = member(call, "params");
      const method = member(call, "method");
      const session = member(params, "session");
      function answer(result: unknown) {
        socket.send(
          JSON.stringify({
            type: "reply",
            id: member(frame, "id"),
            outcome: { ok: { method, result } },
          }),
        );
      }
      if (method === "session.background_work") {
        const rows = lists.get(session) ?? [];
        if (JSON.stringify(member(params, "known")) === JSON.stringify(rows)) {
          pending.push((monitors) => {
            answer({ monitors });
          });
        } else {
          answer({ monitors: rows });
        }
        return;
      }
      if (method === "session.background_stop") {
        stops.push({ node: member(frame, "node"), params });
        const rows = lists.get(session) ?? [];
        const kept = rows.filter(
          (row) => row.watch !== member(params, "watch"),
        );
        lists.set(session, kept);
        answer({ removed: kept.length !== rows.length });
        return;
      }
      server.send(packet);
    });
    server.onMessage((packet) => {
      socket.send(packet);
    });
  });
  return { lists, stops, pending };
}

test("structured chat follows monitors across turns and stops only its selected watch", async ({
  page,
}) => {
  test.skip(
    !canFollowBackgroundWork(Number.MAX_SAFE_INTEGER),
    "Watch protocol is awaiting allocation",
  );
  const bridge = await monitorBridge(page);
  await openUi(page);
  await startSession(page, "laptop", "Structured", "first turn");
  await expect(timeline(page).getByText("echo: first turn")).toBeVisible();
  const session = new URL(page.url()).pathname.split("/").at(-1);
  bridge.lists.set(session, [first]);
  const trigger = page.getByRole("button", { name: "Background work" });
  await trigger.click();
  await expect(page.getByText(first.url, { exact: true })).toBeVisible();
  await expect.poll(() => bridge.pending.length).toBeGreaterThan(0);

  // A live reply changes the open list without reopening the panel.
  bridge.lists.set(session, [first, second]);
  bridge.pending.shift()?.([first, second]);
  await expect(page.getByText(second.url, { exact: true })).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(page.getByText(second.url, { exact: true })).toBeHidden();
  const permission = page.getByRole("group", { name: "Permission request" });
  await permission.getByRole("button", { name: "Allow" }).click();
  await expect(permission).toBeHidden();
  await expect(timeline(page).getByText(/Turn ended · end turn/)).toBeVisible();
  const prompt = page.getByRole("textbox", { name: "Prompt" });
  await prompt.fill("next turn");
  await prompt.press("Enter");
  await expect(timeline(page).getByText("echo: next turn")).toBeVisible();

  await trigger.click();
  const rows = page.getByRole("listitem");
  await rows
    .filter({ hasText: first.url })
    .getByRole("button", { name: "Stop" })
    .click();
  await expect(page.getByText(first.url, { exact: true })).toHaveCount(0);
  await expect(page.getByText(second.url, { exact: true })).toBeVisible();
  expect(bridge.stops).toEqual([
    { node: "laptop", params: { session, watch: first.watch } },
  ]);

  // An outstanding reply for the original panel cannot repopulate a new chat.
  await expect.poll(() => bridge.pending.length).toBeGreaterThan(0);
  const oldReplies = bridge.pending.splice(0);
  await page.keyboard.press("Escape");
  await startSession(page, "laptop", "Structured", "other chat");
  await expect(timeline(page).getByText("echo: other chat")).toBeVisible();
  await trigger.click();
  await expect(page.getByText("No background monitors")).toBeVisible();
  for (const release of oldReplies) release([first, second]);
  await expect(page.getByText("No background monitors")).toBeVisible();
  await expect(page.getByText(second.url, { exact: true })).toHaveCount(0);
});
