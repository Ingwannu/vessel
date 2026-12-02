// Keep the real schedules and actions. Vary only what the fixture node's
// authoritative session list says as the first read and later reads arrive.
import { expect, type Page, test } from "@playwright/test";
import { parse } from "../src/bridge/frames";
import type { SessionInfo } from "../src/wire/proto";
import { loadEnv } from "./fleet";
import { cli } from "./fleet-home";
import { openUi } from "./open";

interface ObservedCall {
  id: number;
  node: string;
  method: "schedule.delete" | "session.list";
}

function observedCall(message: string): ObservedCall | undefined {
  const frame: unknown = JSON.parse(message);
  if (
    typeof frame !== "object" ||
    frame === null ||
    !("type" in frame) ||
    frame.type !== "call" ||
    !("id" in frame) ||
    typeof frame.id !== "number" ||
    !("node" in frame) ||
    typeof frame.node !== "string" ||
    !("call" in frame) ||
    typeof frame.call !== "object" ||
    frame.call === null ||
    !("method" in frame.call) ||
    (frame.call.method !== "schedule.delete" &&
      frame.call.method !== "session.list")
  ) {
    return undefined;
  }
  return { id: frame.id, node: frame.node, method: frame.call.method };
}

async function directoryReplies(page: Page, target: string) {
  const held: (() => void)[] = [];
  const replies = new Map<number, string>();
  let mode: "loading" | "missing" | "present" = "loading";
  let targetInfo: SessionInfo | undefined;
  let otherHasTarget = false;
  let denied: { host: string; release: () => void } | undefined;
  await page.routeWebSocket(/\/api\/ws$/, (socket) => {
    const server = socket.connectToServer();
    socket.onMessage((message) => {
      const frame = observedCall(message.toString());
      if (frame?.method === "schedule.delete") {
        denied = {
          host: frame.node,
          release: () => {
            socket.send(
              JSON.stringify({
                type: "reply",
                id: frame.id,
                outcome: {
                  err: {
                    kind: "remote",
                    error: {
                      code: "forbidden",
                      message: "Fixture owner refused the deletion",
                    },
                  },
                },
              }),
            );
          },
        };
        return;
      }
      if (frame?.method === "session.list") replies.set(frame.id, frame.node);
      server.send(message);
    });
    server.onMessage((message) => {
      const frame = parse(message.toString());
      if (
        frame.type !== "reply" ||
        !("ok" in frame.outcome) ||
        frame.outcome.ok.method !== "session.list"
      ) {
        socket.send(message);
        return;
      }
      const host = replies.get(frame.id);
      replies.delete(frame.id);
      const { result } = frame.outcome.ok;
      const send = (sessions: readonly SessionInfo[]) => {
        socket.send(
          JSON.stringify({
            ...frame,
            outcome: { ok: { method: "session.list", result: sessions } },
          }),
        );
      };
      if (host === "laptop") {
        const found = result.find(({ id }) => id === target);
        if (found !== undefined)
          targetInfo = { ...found, title: "Fixture target restored" };
        const without = result.filter(({ id }) => id !== target);
        if (mode === "loading")
          held.push(() => {
            send(without);
          });
        else if (mode === "present" && targetInfo !== undefined)
          send([...without, targetInfo]);
        else send(without);
      } else if (host === "gpu-box" && targetInfo !== undefined) {
        // The same id under another alias must never supply the laptop row.
        send([...result.filter(({ id }) => id !== target), targetInfo]);
        otherHasTarget = true;
      } else {
        socket.send(message);
      }
    });
  });
  return {
    waiting: () => held.length > 0,
    otherHasTarget: () => otherHasTarget,
    denied: () => denied,
    missing: () => {
      mode = "missing";
      for (const reply of held.splice(0)) reply();
    },
    recover: () => {
      mode = "present";
    },
  };
}

test("moves a heartbeat only for its own loaded directory and restores it after recovery", async ({
  page,
}) => {
  const env = loadEnv();
  const onLaptop = (...args: string[]) =>
    cli(env, ["--node", "laptop", ...args]);
  const title = "Heartbeat live-directory fixture";
  const target = onLaptop(
    "run",
    "claude",
    "--cwd",
    env.root,
    "--structured",
    "--detach",
  ).trim();
  let made = false;
  try {
    onLaptop(
      "schedule",
      "create",
      "--name",
      title,
      "--session",
      target,
      "--every",
      "1d",
      "--prompt",
      "Fixture",
      "--paused",
    );
    made = true;
    const directory = await directoryReplies(page, target);
    await openUi(page);
    await page.getByRole("link", { name: "Schedules", exact: true }).click();
    const row = page.getByRole("listitem").filter({ hasText: title });
    await expect(row.getByText("Paused", { exact: true })).toBeVisible();
    await expect(
      row.getByText(/laptop · Every 1 day · Created .* · Never run/),
    ).toBeVisible();
    await expect(row.getByText("Target gone", { exact: true })).toHaveCount(0);
    await expect.poll(directory.waiting).toBe(true);
    directory.missing();
    await expect(row).toHaveCount(0);
    await page.getByRole("radio", { name: "Ended" }).click();
    await expect(row.getByText("Target gone", { exact: true })).toBeVisible();
    await expect(
      row.getByText("Agent unavailable", { exact: true }),
    ).toBeVisible();
    await expect.poll(directory.otherHasTarget).toBe(true);
    await expect(row.getByText("Target gone", { exact: true })).toBeVisible();

    const trigger = row.getByRole("button", { name: `Actions for ${title}` });
    await trigger.focus();
    await trigger.press("Enter");
    const menu = page.getByRole("menu");
    await expect(menu.getByRole("menuitem")).toHaveText([
      "Edit heartbeat",
      "Delete heartbeat",
    ]);
    await page.keyboard.press("Escape");
    await expect(trigger).toBeFocused();
    await trigger.press("Enter");
    await menu.getByRole("menuitem", { name: "Delete heartbeat" }).click();
    const dialog = page.getByRole("dialog", { name: "Delete heartbeat" });
    await expect(dialog).toContainText(title);
    await dialog.getByRole("button", { name: "Cancel" }).click();
    await expect(row.getByText("Target gone", { exact: true })).toBeVisible();
    expect(directory.denied()).toBeUndefined();

    await trigger.click();
    await menu.getByRole("menuitem", { name: "Delete heartbeat" }).click();
    await dialog.getByRole("button", { name: "Delete", exact: true }).click();
    await expect(row).toHaveCount(0);
    await expect.poll(() => directory.denied()?.host).toBe("laptop");
    directory.denied()?.release();
    await expect(row.getByText("Target gone", { exact: true })).toBeVisible();
    await expect(
      page.getByText("Fixture owner refused the deletion"),
    ).toHaveCount(0);

    directory.recover();
    await expect(row).toHaveCount(0);
    await page.getByRole("radio", { name: "Active" }).click();
    await expect(row.getByText("Paused", { exact: true })).toBeVisible();
    await expect(
      row.getByText("Fixture target restored", { exact: true }),
    ).toBeVisible();
    expect(onLaptop("schedule", "show", title)).toContain("paused");
  } finally {
    if (made) onLaptop("schedule", "delete", title);
    onLaptop("kill", target);
  }
});
