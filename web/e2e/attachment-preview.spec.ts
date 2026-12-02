import { expect, type Page, test } from "@playwright/test";

import { parse } from "../src/bridge/frames";
import { startSession, timeline } from "./kit";
import { openUi } from "./open";

const PNG = Buffer.from(
  "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8DwHwAFBQIAX8jx0gAAAABJRU5ErkJggg==",
  "base64",
);
const BLUE = Buffer.from(
  "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR4nGOQC/jwHwAETAJes2qwaQAAAABJRU5ErkJggg==",
  "base64",
);

function form(page: Page) {
  return page.getByRole("form", { name: "Prompt" });
}

function prompt(page: Page) {
  return form(page).getByRole("textbox", { name: "Prompt" });
}

async function attach(page: Page, files: { name: string; bytes: Buffer }[]) {
  await openUi(page);
  await startSession(page, "laptop", "Structured", "plain");
  await expect(timeline(page).getByText("echo: plain")).toBeVisible();
  await expect(
    timeline(page).getByText(/^Turn ended · end turn/),
  ).toBeVisible();
  const chooser = page.waitForEvent("filechooser");
  await form(page).getByRole("button", { name: "Attach files" }).click();
  await (
    await chooser
  ).setFiles(
    files.map(({ name, bytes }) => ({
      name,
      buffer: bytes,
      mimeType: "image/png",
    })),
  );
}

test("a composer image decode error belongs only to its own preview", async ({
  page,
}) => {
  await attach(page, [
    { name: "broken.png", bytes: Buffer.from("not an image") },
    { name: "good.png", bytes: PNG },
  ]);
  const draft = "unsent preview draft";
  await prompt(page).fill(draft);
  const strip = form(page).getByRole("list", { name: "Attachments" });
  const good = strip.getByRole("button", { name: "Open good.png" });
  const broken = strip.getByRole("button", { name: "Open broken.png" });
  await expect(good.locator("img.attachment-thumb")).toHaveJSProperty(
    "complete",
    true,
  );

  // Delay the actual browser decode error until another attachment is open.
  await page.evaluate(() => {
    const hold = (event: Event) => {
      const image = event.target;
      if (
        !(image instanceof HTMLImageElement) ||
        !image.matches('img.image-full[alt="broken.png"]')
      ) {
        return;
      }
      event.stopImmediatePropagation();
      document.removeEventListener("error", hold, true);
      document.documentElement.dataset["heldPreview"] = "true";
      document.addEventListener(
        "release-preview-decode",
        () => {
          image.dispatchEvent(new Event("error"));
        },
        { once: true },
      );
    };
    document.addEventListener("error", hold, true);
  });
  await broken.click();
  const first = page.getByRole("dialog", { name: "broken.png" });
  await expect(page.locator("html")).toHaveAttribute(
    "data-held-preview",
    "true",
  );
  await expect(first.getByRole("status")).toHaveText("Preparing the image");
  await expect(first.getByRole("alert")).toHaveCount(0);
  await page.keyboard.press("Escape");
  await expect(first).toBeHidden();
  await good.click();
  const next = page.getByRole("dialog", { name: "good.png" });
  await expect(next.getByRole("img", { name: "good.png" })).toBeVisible();
  await page.evaluate(() => {
    document.dispatchEvent(new Event("release-preview-decode"));
  });
  await expect(next.getByRole("img", { name: "good.png" })).toBeVisible();
  await expect(next.getByRole("alert")).toHaveCount(0);
  await page.keyboard.press("Escape");
  await expect(next).toBeHidden();

  await broken.click();
  await expect(first.getByRole("alert")).toHaveText(
    "Could not display the image.",
  );
  await expect(first.getByRole("img")).toHaveCount(0);
  await page.keyboard.press("Escape");
  await expect(first).toBeHidden();
  await strip.getByRole("button", { name: "Remove broken.png" }).click();
  await expect(strip.getByRole("listitem")).toHaveCount(1);
  await expect(good.locator("img.attachment-thumb")).toBeVisible();
  await expect(prompt(page)).toHaveValue(draft);
  await expect(timeline(page).getByText(draft, { exact: true })).toHaveCount(0);
});

function has<K extends string>(
  value: unknown,
  key: K,
): value is Record<K, unknown> {
  return typeof value === "object" && value !== null && key in value;
}

function member(value: unknown, key: string): unknown {
  return has(value, key) ? value[key] : undefined;
}

interface HeldRead {
  active: boolean;
  replies: ((refuse: boolean) => void)[];
}

async function holdFirstImage(page: Page): Promise<HeldRead> {
  let first: string | null = null;
  const observed: HeldRead = {
    active: false,
    replies: [],
  };
  await page.routeWebSocket(/\/api\/ws$/, (socket) => {
    const server = socket.connectToServer();
    const pending = new Set<number>();
    socket.onMessage((packet) => {
      const frame: unknown = JSON.parse(packet.toString());
      const call = member(frame, "call");
      const method = member(call, "method");
      const params = member(call, "params");
      const body = member(params, "content");
      if (method === "session.prompt" && Array.isArray(body)) {
        const blocks: readonly unknown[] = body;
        for (const block of blocks) {
          const attachment = member(block, "attachment");
          const id = member(attachment, "id");
          if (
            typeof id === "string" &&
            member(attachment, "name") === "first.png"
          )
            first = id;
        }
      }
      const id = member(frame, "id");
      if (
        observed.active &&
        first !== null &&
        method === "attachment.read" &&
        member(params, "attachment") === first &&
        typeof id === "number"
      ) {
        pending.add(id);
      }
      server.send(packet);
    });
    server.onMessage((packet) => {
      const frame = parse(packet.toString());
      if (frame.type !== "reply" || !pending.delete(frame.id)) {
        socket.send(packet);
        return;
      }
      observed.replies.push((refuse) => {
        if (refuse) {
          socket.send(
            JSON.stringify({
              type: "reply",
              id: frame.id,
              outcome: {
                err: {
                  kind: "refused",
                  message: "Synthetic image read refusal",
                },
              },
            }),
          );
        } else {
          socket.send(packet);
        }
      });
    });
  });
  return observed;
}

test("a timeline preview reports a refused read, retries, and ignores bytes for a closed image", async ({
  page,
}) => {
  const held = await holdFirstImage(page);
  await attach(page, [
    { name: "first.png", bytes: PNG },
    { name: "second.png", bytes: BLUE },
  ]);
  await prompt(page).fill("describe");
  await prompt(page).press("Enter");
  await expect(
    timeline(page)
      .getByText(/image image\/png \d+ bytes/)
      .first(),
  ).toBeVisible();
  held.active = true;
  await page.reload();

  const tiles = timeline(page).getByRole("list", { name: "Attached files" });
  const openFirst = tiles.getByRole("button", { name: "Open first.png" });
  const first = page.getByRole("dialog", { name: "first.png" });
  await openFirst.click();
  await expect(first.getByRole("status")).toHaveText("Reading the image");
  await expect(first.getByRole("img")).toHaveCount(0);
  await expect(first.getByRole("alert")).toHaveCount(0);
  await expect.poll(() => held.replies.length).toBe(1);
  held.replies[0]?.(true);
  await expect(first.getByRole("alert")).toHaveText(
    "Could not read the image.",
  );
  await page.keyboard.press("Escape");
  await expect(first).toBeHidden();

  await openFirst.click();
  await expect(first.getByRole("status")).toHaveText("Reading the image");
  await expect(first.getByRole("alert")).toHaveCount(0);
  await expect.poll(() => held.replies.length).toBe(2);
  await page.keyboard.press("Escape");
  await expect(first).toBeHidden();
  await tiles.getByRole("button", { name: "Open second.png" }).click();
  const next = page.getByRole("dialog", { name: "second.png" });
  const opened = next.getByRole("img", { name: "second.png" });
  const secondAddress = `data:image/png;base64,${BLUE.toString("base64")}`;
  await expect(opened).toBeVisible();
  await expect(opened).toHaveAttribute("src", secondAddress);

  held.replies[1]?.(false);
  await expect(
    page.locator('button[aria-label="Open first.png"] img'),
  ).toHaveJSProperty("complete", true);
  await expect(opened).toBeVisible();
  await expect(opened).toHaveAttribute("src", secondAddress);
  await expect(next.getByRole("alert")).toHaveCount(0);
  await expect(next.getByRole("img", { name: "first.png" })).toHaveCount(0);
});
