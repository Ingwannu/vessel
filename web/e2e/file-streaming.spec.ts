// Files opens a real paged text document, then follows a binary revision
// written beyond the first page while its authenticated socket was down.

import {
  closeSync,
  ftruncateSync,
  openSync,
  rmSync,
  writeFileSync,
  writeSync,
} from "node:fs";
import { join } from "node:path";

import { expect, test, type WebSocketRoute } from "@playwright/test";

import { loadEnv } from "./fleet";
import { openUi } from "./open";
import { openPanelTab, startInShop } from "./shop";

const NAME = "streaming-viewer-fixture.txt";
const HUGE = "streaming-viewer-refused.txt";
const PAGE = Buffer.from("a text line in the large file\n".repeat(2048));
const BLOCKS = Math.ceil((8 * 1024 * 1024) / PAGE.length) + 1;

function has<K extends string>(
  value: unknown,
  key: K,
): value is Record<K, unknown> {
  return typeof value === "object" && value !== null && key in value;
}

function field(value: unknown, key: string): unknown {
  return has(value, key) ? value[key] : undefined;
}

function writeFixture(path: string) {
  const file = openSync(path, "wx");
  try {
    for (let index = 0; index < BLOCKS; index += 1) {
      writeSync(file, PAGE);
    }
  } finally {
    closeSync(file);
  }
}

test("Files reopens its live large source after reconnect and refuses late binary data", async ({
  page,
}) => {
  const env = loadEnv();
  const shop = join(env.root, "repos", "shop");
  const source = join(shop, NAME);
  const huge = join(shop, HUGE);
  const sockets: WebSocketRoute[] = [];
  let accepting = true;
  await page.routeWebSocket(/\/api\/ws$/, (socket) => {
    if (!accepting) {
      void socket.close();
      return;
    }
    socket.connectToServer();
    sockets.push(socket);
  });

  try {
    writeFixture(source);
    const oversize = openSync(huge, "wx");
    try {
      ftruncateSync(oversize, 64 * 1024 * 1024 + 1);
    } finally {
      closeSync(oversize);
    }
    await openUi(page);
    await startInShop(page, "Local", "Read a streamed file");
    await openPanelTab(page, "Files");
    const tree = page.getByRole("region", { name: "Files" });
    await tree.getByRole("button", { name: NAME, exact: true }).click();
    const viewer = page.getByRole("tabpanel", { name: NAME });
    await expect(viewer.locator(".f-line").first()).toContainText(
      "a text line in the large file",
    );
    await expect(viewer.getByRole("button", { name: "Edit" })).toBeDisabled();

    const first = sockets.at(-1);
    if (first === undefined)
      throw new Error("the mounted Files socket is missing");
    // Write a same-size revision at the far end while the socket is down.
    // A reconnect must compare the replacement with the still-mounted pane.
    accepting = false;
    await first.close();
    const edit = openSync(source, "r+");
    try {
      writeSync(edit, Buffer.from([0xff]), 0, 1, BLOCKS * PAGE.length - 1);
    } finally {
      closeSync(edit);
    }
    accepting = true;
    await expect.poll(() => sockets.length).toBeGreaterThan(1);
    await expect(viewer).toContainText("Binary file preview is not available.");
    await expect(viewer.locator(".f-line")).toHaveCount(0);

    await viewer.getByRole("button", { name: "All files" }).click();
    await tree.getByRole("button", { name: HUGE, exact: true }).click();
    await expect(page.getByRole("tabpanel", { name: HUGE })).toContainText(
      "file data is at most 67108864 bytes",
    );
  } finally {
    rmSync(source, { force: true });
    rmSync(huge, { force: true });
  }
});

test("hiding and revealing a Files view cancels its exact observation and fetches a fresh snapshot", async ({
  page,
}) => {
  const name = "hide-file-observation.txt";
  const file = join(loadEnv().root, "repos", "shop", name);
  const waits: number[] = [];
  const snapshots: number[] = [];
  const cancelled: number[] = [];
  await page.routeWebSocket(/\/api\/ws$/, (socket) => {
    const server = socket.connectToServer();
    socket.onMessage((packet) => {
      const frame: unknown = JSON.parse(packet.toString());
      const id = field(frame, "id");
      if (typeof id === "number") {
        if (field(frame, "type") === "cancel_observation") {
          cancelled.push(id);
        }
        const call = field(frame, "call");
        const params = field(call, "params");
        if (
          field(call, "method") === "file.observe" &&
          field(params, "path") === name
        ) {
          const after = field(params, "after");
          (after === null ? snapshots : waits).push(id);
        }
      }
      server.send(packet);
    });
  });

  writeFileSync(file, "before hiding\n", { flag: "wx" });
  try {
    await openUi(page);
    await startInShop(page, "Local", "Keep the file open");
    await openPanelTab(page, "Files");
    await page
      .getByRole("region", { name: "Files" })
      .getByRole("button", { name, exact: true })
      .click();
    const pane = page.getByRole("tabpanel", { name });
    await expect(pane).toContainText("before hiding");
    await expect.poll(() => waits.length).toBeGreaterThan(0);
    const pending = waits.at(-1);
    await openPanelTab(page, "Changes");
    await expect(pane).toBeHidden();
    await expect.poll(() => cancelled).toContain(pending);

    writeFileSync(file, "changed while hidden\n");
    await openPanelTab(page, name);
    await expect.poll(() => snapshots.length).toBeGreaterThan(1);
    await expect(pane).toContainText("changed while hidden");
  } finally {
    rmSync(file, { force: true });
  }
});
