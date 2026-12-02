// With a real fixture node, hold only the matched queue acknowledgement.
// The two session routes, the draft store and the attachment tray run normally.

import { expect, type Page, test } from "@playwright/test";

import { parse } from "../src/bridge/frames";
import type { CallOutcome } from "../src/wire/bridge";
import type { QueuedPrompt } from "../src/wire/proto";
import { startSession, timeline } from "./kit";
import { openUi } from "./open";

const QUEUED = "queued notes for the source session";
const WHILE_WAITING = "source draft typed while waiting";
const MERGED = `${WHILE_WAITING}\n\n${QUEUED}`;
const OTHER = "ordinary draft in the other session";
const FILE = "queued-notes.txt";
const IMAGE = "queued-dot.png";
const PNG =
  "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8DwHwAFBQIAX8jx0gAAAABJRU5ErkJggg==";

interface Observed {
  entry: QueuedPrompt | null;
  takes: { id: number; node: unknown; params: unknown }[];
  held: { outcome: CallOutcome; release: () => void } | null;
  mergedKeys: unknown[];
  owner: string | null;
  submissions: unknown[];
  attachmentReads: { node: unknown; params: unknown }[];
}

function has<K extends string>(
  value: unknown,
  key: K,
): value is Record<K, unknown> {
  return typeof value === "object" && value !== null && key in value;
}

function member(value: unknown, key: string): unknown {
  return has(value, key) ? value[key] : undefined;
}

async function holdAcknowledgement(page: Page): Promise<Observed> {
  const seen: Observed = {
    entry: null,
    takes: [],
    held: null,
    mergedKeys: [],
    owner: null,
    submissions: [],
    attachmentReads: [],
  };
  page.on("response", (response) => {
    if (
      !response.ok() ||
      new URL(response.url()).pathname !== "/api/composer-drafts"
    )
      return;
    const request: unknown = response.request().postDataJSON();
    if (
      member(request, "op") === "write" &&
      member(member(request, "input"), "text") === MERGED
    ) {
      seen.mergedKeys.push(member(request, "key"));
    }
  });
  await page.routeWebSocket(/\/api\/ws$/, (socket) => {
    const server = socket.connectToServer();
    socket.onMessage((packet) => {
      const frame: unknown = JSON.parse(packet.toString());
      if (member(frame, "type") === "call") {
        const call = member(frame, "call");
        const method = member(call, "method");
        const params = member(call, "params");
        const id = member(frame, "id");
        if (
          method === "session.queue" &&
          member(params, "change") === "remove" &&
          typeof id === "number"
        ) {
          seen.takes.push({ id, node: member(frame, "node"), params });
        }
        if (method === "session.prompt" || method === "session.send") {
          seen.submissions.push(params);
        }
        if (method === "attachment.read") {
          seen.attachmentReads.push({ node: member(frame, "node"), params });
        }
      }
      server.send(packet);
    });
    server.onMessage((packet) => {
      const frame = parse(packet.toString());
      if (
        frame.type === "node" &&
        frame.node === "laptop" &&
        frame.status.state === "connected"
      ) {
        seen.owner = frame.status.node.id;
      }
      if (
        frame.type === "event" &&
        frame.record.event.type === "queue_changed"
      ) {
        seen.entry ??=
          frame.record.event.queue.entries.find((entry) =>
            entry.content.some(
              (block) => block.type === "text" && block.text === QUEUED,
            ),
          ) ?? null;
      }
      if (
        frame.type === "reply" &&
        frame.id === seen.takes[0]?.id &&
        seen.held === null
      ) {
        seen.held = {
          outcome: frame.outcome,
          release: () => {
            socket.send(packet);
          },
        };
        return;
      }
      socket.send(packet);
    });
  });
  return seen;
}

function composer(page: Page) {
  return page.getByRole("form", { name: "Prompt" });
}

function text(page: Page) {
  return composer(page).getByRole("textbox", { name: "Prompt" });
}

async function queuePrompt(page: Page): Promise<void> {
  const primary = composer(page).getByRole("button", { name: "Queue message" });
  const steer = composer(page).getByRole("button", { name: "Steer message" });
  await expect(primary.or(steer)).toBeVisible();
  await text(page).press(
    (await primary.isVisible()) ? "Enter" : "ControlOrMeta+Enter",
  );
}

async function showSession(page: Page, path: string): Promise<void> {
  await page
    .getByRole("navigation")
    .locator(`a[href="${path}"]`)
    .first()
    .click();
  await expect(page).toHaveURL((url) => url.pathname === path);
  await expect(timeline(page)).toBeVisible();
}

test("a guarded queue acknowledgement restores text and attachment only to its original session", async ({
  page,
}) => {
  const seen = await holdAcknowledgement(page);
  await openUi(page);
  await startSession(page, "laptop", "Structured", "plain");
  await expect(timeline(page).getByText("echo: plain")).toBeVisible();
  const other = new URL(page.url()).pathname;
  await text(page).fill(OTHER);

  await startSession(page, "laptop", "Structured", "wait");
  await expect(timeline(page).getByText("turn 1")).toBeVisible();
  const source = new URL(page.url()).pathname;
  const session = source.split("/").at(-1);
  const strip = composer(page).getByRole("list", { name: "Attachments" });
  const chooser = page.waitForEvent("filechooser");
  await composer(page).getByRole("button", { name: "Attach files" }).click();
  await (
    await chooser
  ).setFiles({
    name: FILE,
    mimeType: "text/plain",
    buffer: Buffer.from("synthetic queued attachment"),
  });
  await expect(strip).toContainText(FILE);
  await text(page).fill(QUEUED);
  await queuePrompt(page);
  const queue = page.getByRole("region", { name: /queued messages$/ });
  await expect(queue).toContainText(QUEUED);
  await expect(text(page)).toHaveValue("");
  await expect(strip).toBeHidden();
  const entry = seen.entry;
  const attachment = entry?.content.find(
    (block) => block.type === "attachment",
  );
  if (entry === null || attachment === undefined || session === undefined) {
    throw new Error("Expected the source session and its queued attachment");
  }
  expect(attachment.attachment.name).toBe(FILE);

  const before = seen.submissions.length;
  await queue.getByRole("button", { name: "Edit queued message" }).click();
  await expect.poll(() => seen.held !== null).toBe(true);
  const acknowledgement = seen.held;
  if (acknowledgement === null)
    throw new Error("Expected a held acknowledgement");
  expect(seen.takes.map(({ node, params }) => ({ node, params }))).toEqual([
    {
      node: "laptop",
      params: {
        session,
        change: "remove",
        entry: entry.id,
        expected_revision: entry.revision,
      },
    },
  ]);
  expect(acknowledgement.outcome).toMatchObject({
    ok: { method: "session.queue", result: { queue: { entries: [] } } },
  });
  await expect(text(page)).toHaveValue("");
  await expect(strip).toBeHidden();
  await text(page).fill(WHILE_WAITING);
  await showSession(page, other);
  await expect(text(page)).toHaveValue(OTHER);
  await expect(strip).toBeHidden();
  expect(seen.mergedKeys).toEqual([]);

  acknowledgement.release();
  // The original draft is written while the other session is still visible.
  await expect
    .poll(() => seen.mergedKeys)
    .toEqual([{ kind: "session", node: seen.owner, session }]);
  await expect(text(page)).toHaveValue(OTHER);
  await expect(strip).toBeHidden();
  expect(seen.submissions).toHaveLength(before);

  await showSession(page, source);
  await expect(queue).toBeHidden();
  await expect(text(page)).toHaveValue(MERGED);
  await expect(strip.getByRole("listitem")).toHaveText([FILE]);
  // An explicit send uses the same attachment reference in its original session.
  await queuePrompt(page);
  await expect.poll(() => seen.submissions.length).toBe(before + 1);
  expect(seen.submissions.at(-1)).toMatchObject({
    session,
    content: [{ type: "text", text: MERGED }, attachment],
  });
  await expect(queue).toContainText(QUEUED);
  await expect(strip).toBeHidden();
});

test("an image recovered from the queue opens from its original session without sending", async ({
  page,
}) => {
  const seen = await holdAcknowledgement(page);
  await openUi(page);
  await startSession(page, "laptop", "Structured", "wait");
  await expect(timeline(page).getByText("turn 1")).toBeVisible();
  const session = new URL(page.url()).pathname.split("/").at(-1);
  const attach = composer(page).getByRole("button", { name: "Attach files" });
  const chooser = page.waitForEvent("filechooser");
  await attach.click();
  await (
    await chooser
  ).setFiles([
    { name: FILE, mimeType: "text/plain", buffer: Buffer.from("notes") },
    { name: IMAGE, mimeType: "image/png", buffer: Buffer.from(PNG, "base64") },
  ]);
  await text(page).fill(QUEUED);
  await queuePrompt(page);
  const queue = page.getByRole("region", { name: /queued messages$/ });
  await expect(queue).toContainText(QUEUED);
  await expect(text(page)).toHaveValue("");
  const image = seen.entry?.content.find(
    (block) => block.type === "attachment" && block.attachment.kind === "image",
  );
  if (image?.type !== "attachment" || session === undefined) {
    throw new Error("Expected an uploaded image in the original queue entry");
  }

  // Clear the page's local image cache so this has to use attachment.read.
  await page.reload();
  await expect(queue).toContainText(QUEUED);
  await expect(text(page)).toHaveValue("");
  await queue.getByRole("button", { name: "Edit queued message" }).click();
  await expect.poll(() => seen.held !== null).toBe(true);
  const acknowledgement = seen.held;
  if (acknowledgement === null)
    throw new Error("Expected an acknowledgement for the queue take");
  acknowledgement.release();

  const strip = composer(page).getByRole("list", { name: "Attachments" });
  await expect(text(page)).toHaveValue(QUEUED);
  await expect(strip.getByRole("listitem")).toHaveText([FILE, IMAGE]);
  expect(seen.attachmentReads).toEqual([]);
  const before = seen.submissions.length;
  await strip.getByRole("button", { name: `Open ${IMAGE}` }).press("Enter");
  const dialog = page.getByRole("dialog", { name: IMAGE });
  const full = dialog.getByRole("img", { name: IMAGE });
  await expect(full).toHaveAttribute("src", `data:image/png;base64,${PNG}`);
  await expect(full).toHaveJSProperty("naturalWidth", 1);
  expect(seen.attachmentReads).toEqual([
    {
      node: "laptop",
      params: { session, attachment: image.attachment.id, offset: 0 },
    },
  ]);
  await page.keyboard.press("Escape");
  await expect(dialog).toBeHidden();
  await expect(text(page)).toHaveValue(QUEUED);
  await expect(strip.getByRole("listitem")).toHaveText([FILE, IMAGE]);
  expect(seen.takes).toHaveLength(1);
  expect(seen.submissions).toHaveLength(before);
});
