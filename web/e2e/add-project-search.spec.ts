import { expect, type Page, test } from "@playwright/test";

import { callIdOf } from "../src/bridge/ids";
import type { CallOutcome, ServerFrame } from "../src/wire/bridge";
import type { Repository } from "../src/wire/proto";
import { member } from "./add-project-replies";
import { choose } from "./kit";
import { openUi } from "./open";

const first = "/home/fixture/z-ranked";
const last = "/home/fixture/a-ranked";
const repositories: Repository[] = ["fixture/z-ranked", "fixture/a-ranked"].map(
  (path) => ({
    path,
    visibility: "public",
    updated_at: "2026-11-19T00:00:00Z",
    clone_url: `https://github.com/${path}.git`,
  }),
);

interface SearchCall {
  method: "folder.suggest" | "forge.repos";
  host: string;
  query: string;
  limit: unknown;
}

/** Script only search replies on the authenticated browser socket. Forge
 * results require no provider account. Everything else uses the real app.
 */
async function searchReplies(page: Page) {
  const calls: SearchCall[] = [];
  const waiting = new Map<string, (outcome: CallOutcome) => void>();
  await page.routeWebSocket(/\/api\/ws$/u, (socket) => {
    const server = socket.connectToServer();
    socket.onMessage((packet) => {
      const frame: unknown = JSON.parse(packet.toString());
      const call = member(frame, "call");
      const params = member(call, "params");
      const method = member(call, "method");
      const query = member(params, "query");
      const host = member(frame, "node");
      const id = member(frame, "id");
      if (
        member(frame, "type") !== "call" ||
        (method !== "forge.repos" &&
          (method !== "folder.suggest" ||
            typeof query !== "string" ||
            !query.startsWith("fixture-"))) ||
        typeof host !== "string" ||
        typeof query !== "string" ||
        typeof id !== "number"
      ) {
        server.send(packet);
        return;
      }
      calls.push({ method, host, query, limit: member(params, "limit") });
      const send = (outcome: CallOutcome): void => {
        const reply: ServerFrame = { type: "reply", id: callIdOf(id), outcome };
        socket.send(JSON.stringify(reply));
      };
      if (method === "forge.repos" && query === "") {
        send(repoAnswer(host === "laptop" ? repositories : []));
      } else {
        waiting.set(`${host}:${query}`, send);
      }
    });
  });
  return { calls, waiting };
}

function folderAnswer(paths: string[]): CallOutcome {
  return {
    ok: {
      method: "folder.suggest",
      result: {
        folders: paths.map((path) => ({ path, shown: path })),
        more: false,
      },
    },
  };
}

function repoAnswer(rows: Repository[]): CallOutcome {
  return {
    ok: {
      method: "forge.repos",
      result: {
        access: { access: "ready", login: "fixture" },
        repositories: rows,
      },
    },
  };
}

test("Add Project retains ranked host search rows across pending queries and restores keyboard selection across tabs", async ({
  page,
}) => {
  const { calls, waiting } = await searchReplies(page);
  const origin = await openUi(page);
  await page.goto(`${origin}/settings/projects?machine=laptop`);
  await expect(
    page.getByRole("heading", { name: "Projects on laptop" }),
  ).toBeVisible();
  await page.getByRole("button", { name: "Add project" }).last().click();
  const sheet = page.getByRole("dialog", { name: "Add project", exact: true });
  const folder = sheet.getByRole("textbox", { name: /Search directories/ });
  const open = sheet.getByRole("button", { name: "Open project", exact: true });
  await folder.fill("fixture-folders");
  await expect.poll(() => waiting.has("laptop:fixture-folders")).toBe(true);
  waiting.get("laptop:fixture-folders")?.(folderAnswer([first, last]));
  const folderRows = sheet.getByRole("button", {
    name: /\/home\/fixture\/[za]-ranked/,
  });
  await expect(folderRows).toHaveText([/z-ranked/u, /a-ranked/u]);
  await folder.fill("fixture-folders-wait");
  await expect
    .poll(() => waiting.has("laptop:fixture-folders-wait"))
    .toBe(true);
  await expect(sheet.getByText("Loading...", { exact: true })).toBeVisible();
  await expect(folderRows).toHaveText([/z-ranked/u, /a-ranked/u]);
  await expect(open).toBeDisabled();
  await folder.press("ArrowUp");
  await expect(folderRows.last()).toHaveAttribute("data-active", "");
  await expect(open).toBeEnabled();
  await folder.press("ArrowDown");
  await expect(folderRows.first()).toHaveAttribute("data-active", "");
  waiting.get("laptop:fixture-folders-wait")?.(folderAnswer([]));
  await expect(
    sheet.getByText("No matching folders", { exact: true }),
  ).toBeVisible();

  await folder.press("ControlOrMeta+2");
  const repo = sheet.getByRole("textbox", {
    name: /Search or enter a GitHub repository/,
  });
  await expect(repo).toBeFocused();
  const repoRows = sheet.getByRole("button", { name: /fixture\/[za]-ranked/ });
  await expect(repoRows).toHaveText(["fixture/z-ranked", "fixture/a-ranked"]);
  await repo.fill("fixture-repos-wait");
  await expect.poll(() => waiting.has("laptop:fixture-repos-wait")).toBe(true);
  await expect(sheet.getByText("Loading...", { exact: true })).toBeVisible();
  await expect(repoRows).toHaveText(["fixture/z-ranked", "fixture/a-ranked"]);
  const clone = sheet.getByRole("button", {
    name: "Clone project",
    exact: true,
  });
  await expect(clone).toBeDisabled();
  await repo.press("ArrowUp");
  await expect(repoRows.last()).toHaveAttribute("data-active", "");
  await expect(clone).toBeEnabled();
  waiting.get("laptop:fixture-repos-wait")?.(
    repoAnswer([...repositories].reverse()),
  );
  await expect(repoRows).toHaveText(["fixture/a-ranked", "fixture/z-ranked"]);
  await expect(repoRows.first()).toHaveAttribute("data-active", "");
  await repo.press("ControlOrMeta+1");
  await expect(folder).toHaveValue("fixture-folders-wait");
  await folder.press("ControlOrMeta+2");
  await expect(repo).toHaveValue("fixture-repos-wait");
  await expect(repoRows.first()).toHaveAttribute("data-active", "");
  await repo.fill("fixture-old-host");
  await expect.poll(() => waiting.has("laptop:fixture-old-host")).toBe(true);
  await choose(
    page,
    sheet.getByRole("combobox", { name: "Machine", exact: true }),
    /gpu-box/u,
  );
  await expect(repo).toHaveValue("fixture-old-host");
  await expect.poll(() => waiting.has("gpu-box:fixture-old-host")).toBe(true);
  waiting.get("laptop:fixture-old-host")?.(repoAnswer(repositories));
  await expect(repoRows).toHaveCount(0);
  await expect(sheet.getByText("Loading...", { exact: true })).toBeVisible();
  waiting.get("gpu-box:fixture-old-host")?.(repoAnswer([]));
  await expect(
    sheet.getByText("No matching repositories", { exact: true }),
  ).toBeVisible();
  await repo.press("ControlOrMeta+1");
  await expect(folder).toHaveValue("fixture-folders-wait");
  await folder.press("ControlOrMeta+2");
  await repo.press("Escape");
  await expect(sheet).toBeHidden();

  expect(calls).toEqual(
    expect.arrayContaining([
      {
        method: "folder.suggest",
        host: "laptop",
        query: "fixture-folders",
        limit: 30,
      },
      {
        method: "forge.repos",
        host: "laptop",
        query: "fixture-repos-wait",
        limit: 30,
      },
    ]),
  );
});
