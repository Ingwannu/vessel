import {
  expect,
  type Locator,
  type Page,
  type Response,
  type WebSocketRoute,
  test,
} from "@playwright/test";

import { choose, newSessionPage, startSession, timeline } from "./kit";
import { launchAt, launchUi, openUi } from "./open";
import { startInShop } from "./shop";
import { parse } from "../src/bridge/frames";

const PNG =
  "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8DwHwAFBQIAX8jx0gAAAABJRU5ErkJggg==";

function property(value: unknown, name: string): unknown {
  return typeof value === "object" && value !== null && name in value
    ? Reflect.get(value, name)
    : undefined;
}

function form(page: Page): Locator {
  return page.getByRole("form", { name: "Prompt" });
}

function prompt(page: Page): Locator {
  return form(page).getByRole("textbox", { name: "Prompt" });
}

function strip(page: Page): Locator {
  return form(page).getByRole("list", { name: "Attachments" });
}

function write(
  page: Page,
  state: string,
  text?: string,
  attachments?: number,
): Promise<Response> {
  return page.waitForResponse((response) => {
    if (
      !response.ok() ||
      new URL(response.url()).pathname !== "/api/composer-drafts"
    )
      return false;
    const payload: unknown = response.request().postDataJSON();
    if (
      property(payload, "op") !== "write" ||
      property(payload, "lifecycle") !== state
    )
      return false;
    const input = property(payload, "input");
    const files = property(input, "files");
    return (
      (text === undefined || property(input, "text") === text) &&
      (attachments === undefined ||
        (Array.isArray(files) && files.length === attachments))
    );
  });
}

async function pick(
  page: Page,
  name: string,
  workspace = false,
): Promise<void> {
  if (workspace)
    await form(page).getByRole("button", { name: "Add", exact: true }).click();
  const picked = page.waitForEvent("filechooser");
  await page
    .getByRole("button", {
      name: workspace ? "Attach files to this message" : "Attach files",
      exact: true,
    })
    .click();
  await (
    await picked
  ).setFiles({
    name,
    mimeType: "text/plain",
    buffer: Buffer.from("fixture file"),
  });
  if (workspace) await page.keyboard.press("Escape");
}

async function pasteImage(page: Page): Promise<void> {
  await prompt(page).evaluate((field, png) => {
    const buffer = Uint8Array.from(atob(png), (byte) => byte.charCodeAt(0));
    const data = new DataTransfer();
    data.items.add(new File([buffer], "pasted.png", { type: "image/png" }));
    field.dispatchEvent(
      new ClipboardEvent("paste", {
        bubbles: true,
        cancelable: true,
        clipboardData: data,
      }),
    );
  }, PNG);
}

function observeSends(page: Page): readonly string[] {
  const calls: string[] = [];
  page.on("websocket", (socket) => {
    socket.on("framesent", ({ payload }) => {
      const frame: unknown = JSON.parse(payload.toString());
      const method = property(property(frame, "call"), "method");
      if (
        typeof method === "string" &&
        /^(worktree[.]create|session[.](create|send|prompt)|attachment[.](begin|write|finish))$/.test(
          method,
        )
      ) {
        calls.push(method);
      }
    });
  });
  return calls;
}

async function holdPromptReply(
  page: Page,
  text: string,
  refusal?: string,
): Promise<{
  release: (() => void) | null;
}> {
  const held: { release: (() => void) | null } = { release: null };
  await page.routeWebSocket(/\/api\/ws$/, (socket) => {
    const server = socket.connectToServer();
    let pending: number | null = null;
    socket.onMessage((packet) => {
      const frame: unknown = JSON.parse(packet.toString());
      const call = property(frame, "call");
      const id = property(frame, "id");
      const content = property(property(call, "params"), "content");
      if (
        property(call, "method") === "session.prompt" &&
        typeof id === "number" &&
        Array.isArray(content) &&
        content.some((block: unknown) => property(block, "text") === text)
      ) {
        if (refusal !== undefined) {
          held.release = () => {
            socket.send(
              JSON.stringify({
                type: "reply",
                id,
                outcome: { err: { kind: "refused", message: refusal } },
              }),
            );
          };
          return;
        }
        pending = id;
      }
      server.send(packet);
    });
    server.onMessage((packet) => {
      const frame = parse(packet.toString());
      if (frame.type === "reply" && frame.id === pending) {
        pending = null;
        held.release = () => {
          socket.send(packet);
        };
      } else {
        socket.send(packet);
      }
    });
  });
  return held;
}

async function newWorkspaceDraft(page: Page): Promise<void> {
  await page.getByRole("button", { name: "New tab", exact: true }).click();
  await page.getByRole("menuitem", { name: "Agent", exact: true }).click();
  await expect(form(page)).toBeVisible();
  await expect(prompt(page)).toBeEnabled();
}

test("a fresh browser launch restores ordinary session files, pasted image and text without sending", async ({
  page,
}) => {
  test.setTimeout(120_000);
  const origin = await openUi(page);
  await startSession(page, "laptop", "Structured", "plain");
  await expect(timeline(page).getByText("echo: plain")).toBeVisible();
  const session = new URL(page.url()).pathname;
  const saved = write(page, "active", "describe", 2);
  await prompt(page).fill("describe");
  await pick(page, "ordinary.txt");
  await pasteImage(page);
  await saved;
  await expect(strip(page).getByRole("listitem")).toHaveCount(2);

  const again = await page.context().newPage();
  const calls = observeSends(again);
  const launched = await launchUi(again);
  expect(launched.origin).not.toBe(origin);
  await page.close();
  await again.goto(launchAt(launched.url, session));
  await expect(prompt(again)).toHaveValue("describe");
  await expect(strip(again)).toContainText("ordinary.txt");
  await expect(strip(again)).toContainText("pasted.png");
  await expect(strip(again).locator("img.attachment-thumb")).toHaveJSProperty(
    "complete",
    true,
  );
  expect(calls).toEqual([]);

  const sent = write(again, "sent");
  await prompt(again).press("Enter");
  await expect(
    timeline(again).getByText(/link ordinary\.txt text\/plain 12 read 12/),
  ).toBeVisible();
  await expect(
    timeline(again).getByText(/image image\/png \d+ bytes/),
  ).toBeVisible();
  await sent;
  await again.reload();
  await expect(prompt(again)).toHaveValue("");
  await expect(strip(again)).toBeHidden();
  await expect(
    timeline(again).getByRole("button", { name: "Open pasted.png" }),
  ).toBeEnabled();
  await again.close();
});

test("a workspace draft reopens on its real tab and confirmed close leaves its replacement empty", async ({
  page,
}) => {
  test.setTimeout(120_000);
  const origin = await openUi(page);
  await startInShop(page, "Local", "plain");
  await expect(page).toHaveURL(/\/sessions\/laptop\/[^/]+$/);
  await expect(timeline(page).getByText("echo: plain")).toBeVisible();
  const session = new URL(page.url()).pathname;
  await newWorkspaceDraft(page);
  const saved = write(page, "active", "workspace draft only", 1);
  await prompt(page).fill("workspace draft only");
  await pick(page, "tab-note.txt", true);
  await saved;

  const again = await page.context().newPage();
  const calls = observeSends(again);
  const launched = await launchUi(again);
  expect(launched.origin).not.toBe(origin);
  await page.close();
  await again.goto(launchAt(launched.url, session));
  await expect(timeline(again).getByText("echo: plain")).toBeVisible();
  await expect(prompt(again)).toHaveValue("");
  await newWorkspaceDraft(again);
  await expect(prompt(again)).toHaveValue("workspace draft only");
  await expect(strip(again)).toContainText("tab-note.txt");

  const tabs = again.getByRole("tablist", {
    name: "Workspace tabs",
    exact: true,
  });
  const closeTab = tabs.getByRole("button", {
    name: "Close · New tab",
    exact: true,
  });
  await closeTab.click();
  const confirm = again.getByRole("dialog", {
    name: "Close unsaved tab?",
    exact: true,
  });
  await confirm.getByRole("button", { name: "Cancel", exact: true }).click();
  await expect(confirm).toBeHidden();
  await expect(prompt(again)).toHaveValue("workspace draft only");
  await closeTab.click();
  const abandoned = write(again, "abandoned");
  await confirm.getByText("Close", { exact: true }).click();
  await abandoned;
  await expect(tabs.getByRole("tab", { name: /^New tab/ })).toHaveCount(0);
  await newWorkspaceDraft(again);
  await expect(prompt(again)).toHaveValue("");
  await expect(strip(again)).toBeHidden();
  expect(calls).toEqual([]);
  await again.close();
});

test("a delayed send acknowledgement cannot clear a newer editor on a second UI launch", async ({
  page,
}) => {
  test.setTimeout(120_000);
  const original = "original submitted draft";
  const newer = "newer unsent words";
  const held = await holdPromptReply(page, original);
  await openUi(page);
  await startSession(page, "laptop", "Structured", "plain");
  await expect(timeline(page).getByText("echo: plain")).toBeVisible();
  const session = new URL(page.url()).pathname;
  const saved = write(page, "active", original, 0);
  await prompt(page).fill(original);
  await saved;
  await prompt(page).press("Enter");
  await expect.poll(() => held.release !== null).toBe(true);

  const other = await page.context().newPage();
  const launched = await launchUi(other);
  await other.goto(launchAt(launched.url, session));
  await expect(prompt(other)).toHaveValue(original);
  const written = write(other, "active", newer, 1);
  await prompt(other).fill(newer);
  await pick(other, "later.txt");
  await written;

  const refusedSettlement = page.waitForResponse(
    (response) =>
      new URL(response.url()).pathname === "/api/composer-drafts" &&
      response.status() === 409,
  );
  held.release?.();
  await refusedSettlement;
  await other.reload();
  await expect(prompt(other)).toHaveValue(newer);
  await expect(strip(other)).toContainText("later.txt");
  await expect(
    timeline(other).getByText(original, { exact: true }),
  ).toHaveCount(1);
  await other.close();
});

test("reopening the standalone new-worktree draft restores input without creating a worktree", async ({
  page,
}) => {
  test.setTimeout(120_000);
  const origin = await openUi(page);
  await newSessionPage(page, "laptop", "Structured");
  await choose(
    page,
    page.getByRole("combobox", { name: "Project" }),
    /^shop\b/,
  );
  await choose(
    page,
    page.getByRole("combobox", { name: "Where it runs" }),
    /^New worktree/,
  );
  const route = new URL(page.url()).pathname;
  const unauthenticated = await page.request.post(
    `${origin}/api/composer-drafts`,
    {
      data: { op: "read", key: { kind: "new" } },
    },
  );
  expect(unauthenticated.status()).toBe(401);
  const saved = write(page, "active", "unsent worktree setup", 1);
  await prompt(page).fill("unsent worktree setup");
  await pick(page, "setup.txt", true);
  await saved;

  const again = await page.context().newPage();
  const calls = observeSends(again);
  const launched = await launchUi(again);
  expect(launched.origin).not.toBe(origin);
  await page.close();
  await again.goto(launchAt(launched.url, route));
  await expect(prompt(again)).toHaveValue("unsent worktree setup");
  await expect(strip(again)).toContainText("setup.txt");
  expect(calls).toEqual([]);
  const emptied = write(again, "active", "", 0);
  await strip(again).getByRole("button", { name: "Remove setup.txt" }).click();
  await prompt(again).fill("");
  await emptied;
  await again.close();
});

test("a refused prompt leaves its ordinary draft and attachment available after reload", async ({
  page,
}) => {
  const words = "refused with original bytes";
  const message = "Synthetic delivery refusal";
  const held = await holdPromptReply(page, words, message);
  await openUi(page);
  await startSession(page, "laptop", "Structured", "plain");
  await expect(timeline(page).getByText("echo: plain")).toBeVisible();
  const saved = write(page, "active", words, 1);
  await prompt(page).fill(words);
  await pick(page, "keep-this.txt");
  await saved;
  await prompt(page).press("Enter");
  await expect.poll(() => held.release !== null).toBe(true);
  held.release?.();
  await expect(
    page.getByRole("alert").filter({ hasText: message }),
  ).toBeVisible();
  await page.reload();
  await expect(prompt(page)).toHaveValue(words);
  await expect(strip(page)).toContainText("keep-this.txt");
  await expect(timeline(page).getByText(words, { exact: true })).toHaveCount(0);
});

test("a failed attachment upload retries from the original draft and sends only on explicit Send", async ({
  page,
}) => {
  let refuse = true;
  let prompts = 0;
  const message = "Synthetic attachment finish interruption";
  await page.routeWebSocket(/\/api\/ws$/, (socket) => {
    const server = socket.connectToServer();
    socket.onMessage((packet) => {
      const frame: unknown = JSON.parse(packet.toString());
      const method = property(property(frame, "call"), "method");
      const id = property(frame, "id");
      if (method === "session.prompt") prompts += 1;
      if (method === "attachment.finish" && refuse && typeof id === "number") {
        refuse = false;
        socket.send(
          JSON.stringify({
            type: "reply",
            id,
            outcome: { err: { kind: "failed", message } },
          }),
        );
        return;
      }
      server.send(packet);
    });
  });

  await openUi(page);
  await startSession(page, "laptop", "Structured", "plain");
  await expect(timeline(page).getByText("echo: plain")).toBeVisible();
  const before = prompts;
  const words = "send after explicit retry";
  const saved = write(page, "active", words, 1);
  await prompt(page).fill(words);
  await pick(page, "retry.txt");
  await saved;
  await prompt(page).press("Enter");
  const retry = strip(page).getByRole("button", {
    name: "Retry upload for retry.txt",
  });
  await expect(retry).toBeVisible();
  await expect(prompt(page)).toHaveValue(words);
  expect(prompts).toBe(before);
  await retry.click();
  await expect(retry).toHaveCount(0);
  expect(prompts).toBe(before);

  const sent = write(page, "sent");
  await prompt(page).press("Enter");
  await sent;
  await expect(timeline(page).getByText(words, { exact: true })).toHaveCount(1);
  expect(prompts).toBe(before + 1);
  await page.reload();
  await expect(prompt(page)).toHaveValue("");
  await expect(strip(page)).toBeHidden();
});

test("an accepted attachment settles its original draft after navigation", async ({
  page,
}) => {
  const words = "sent away from this editor";
  const held = await holdPromptReply(page, words);
  await openUi(page);
  await startSession(page, "laptop", "Structured", "plain");
  await expect(timeline(page).getByText("echo: plain")).toBeVisible();
  const session = page.url();
  const active = write(page, "active", words, 1);
  await prompt(page).fill(words);
  await pick(page, "delivered.txt");
  await active;
  await prompt(page).press("Enter");
  await expect.poll(() => held.release !== null).toBe(true);
  await page
    .getByRole("navigation", { name: "Sidebar" })
    .getByRole("link", { name: /^Board(?: \d+)?$/ })
    .click();
  await expect(
    page.getByRole("group", { name: "Sessions by status" }),
  ).toBeVisible();
  const sent = write(page, "sent");
  held.release?.();
  await sent;
  await page.goBack();
  await expect(page).toHaveURL(session);
  await expect(prompt(page)).toBeEnabled();
  await expect(prompt(page)).toHaveValue("");
  await expect(strip(page)).toBeHidden();
  await expect(timeline(page).getByText(words, { exact: true })).toHaveCount(1);
});

test("session draft edits during a disconnected bridge survive reconnect and reload", async ({
  page,
}) => {
  test.setTimeout(120_000);
  let failing = false;
  const live: WebSocketRoute[] = [];
  await page.routeWebSocket(/\/api\/ws$/, (socket) => {
    if (failing) {
      void socket.close();
      return;
    }
    socket.connectToServer();
    live.push(socket);
  });
  await openUi(page);
  await startSession(page, "laptop", "Structured", "plain");
  await expect(timeline(page).getByText("echo: plain")).toBeVisible();
  const first = write(page, "active", "before reconnect", 1);
  await prompt(page).fill("before reconnect");
  await pick(page, "retained.txt");
  await first;

  failing = true;
  for (const socket of live.splice(0)) await socket.close();
  await expect(page.getByText("vessel ui · disconnected")).toBeVisible({
    timeout: 30_000,
  });
  await expect(prompt(page)).toHaveValue("before reconnect");
  await expect(strip(page)).toContainText("retained.txt");
  const current = "edited while disconnected";
  await prompt(page).fill(current);
  const kept = write(page, "active", current, 1);
  failing = false;
  await page.getByRole("button", { name: "Retry", exact: true }).click();
  await kept;

  await page.reload();
  await expect(prompt(page)).toHaveValue(current);
  await expect(strip(page)).toContainText("retained.txt");
  await expect(timeline(page).getByText(current, { exact: true })).toHaveCount(
    0,
  );
});
