import { mkdtempSync, realpathSync } from "node:fs";
import { join } from "node:path";

import { expect, test } from "@playwright/test";

import { parse } from "../src/bridge/frames";
import { loadEnv } from "./fleet";
import { openUi } from "./open";

test("opens the same empty workspace twice and requires reinspection before restore", async ({
  page,
}) => {
  const directory = realpathSync(
    mkdtempSync(join(loadEnv().root, "workspace-open-")),
  );
  let staleArchive = false;
  await page.routeWebSocket(/\/api\/ws$/u, (socket) => {
    const server = socket.connectToServer();
    server.onMessage((packet) => {
      if (!staleArchive) {
        socket.send(packet);
        return;
      }
      const frame = parse(packet.toString());
      if (
        frame.type !== "reply" ||
        !("ok" in frame.outcome) ||
        frame.outcome.ok.method !== "workspace.registry"
      ) {
        socket.send(packet);
        return;
      }
      const snapshot = frame.outcome.ok.result;
      const workspaces = snapshot.workspaces.map((workspace) =>
        workspace.path === directory
          ? {
              ...workspace,
              lifecycle: {
                kind: "archived" as const,
                at: "2026-10-06T00:00:00Z",
              },
            }
          : workspace,
      );
      socket.send(
        JSON.stringify({
          ...frame,
          outcome: {
            ok: { ...frame.outcome.ok, result: { ...snapshot, workspaces } },
          },
        }),
      );
    });
  });
  const origin = await openUi(page);
  const settings = `${origin}/settings/projects?machine=laptop`;
  const open = async (): Promise<void> => {
    await page.goto(settings);
    await expect(
      page.getByRole("heading", { name: "Projects on laptop" }),
    ).toBeVisible();
    await page.getByRole("button", { name: "Workspaces", exact: true }).click();
    const picker = page.getByRole("dialog", {
      name: "Workspaces",
      exact: true,
    });
    const path = picker.getByRole("textbox", { name: "Workspace directory" });
    await path.fill(directory);
    await path.press("Enter");
    await expect(page).toHaveURL(
      /\/workspaces\/laptop\/[\da-f-]+\/[\da-f-]+$/u,
    );
    await expect(
      page.getByRole("heading", { name: directory, exact: true }),
    ).toBeVisible();
    await expect(
      page.getByText("No sessions in this workspace yet.", { exact: true }),
    ).toBeVisible();
  };
  await open();
  const first = page.url();
  await open();
  await expect(page).toHaveURL(first);
  await page.reload();
  await expect(
    page.getByRole("heading", { name: directory, exact: true }),
  ).toBeVisible();
  // Present a stale archived snapshot while the node remains active. The
  // real restore call must be refused until the person re-inspects.
  staleArchive = true;
  await page.reload();
  await expect(
    page.getByText("This workspace is archived.", { exact: true }),
  ).toBeVisible();
  const restore = page.getByRole("button", {
    name: "Restore workspace",
    exact: true,
  });
  await restore.click();
  await expect(
    page.getByText(/workspace is no longer archived at the supplied revision/u),
  ).toBeVisible();
  await expect(restore).toBeDisabled();
  staleArchive = false;
  await page
    .getByRole("button", { name: "Refresh workspace", exact: true })
    .click();
  await expect(
    page.getByText("No sessions in this workspace yet.", { exact: true }),
  ).toBeVisible();
  await expect(page).toHaveURL(first);
  const wrong = first.replace(
    /(\/workspaces\/laptop\/)[^/]+/u,
    (_match, prefix: string) => `${prefix}00000000-0000-4000-8000-000000000001`,
  );
  await page.goto(wrong);
  await expect(
    page.getByText("The original machine is no longer connected.", {
      exact: true,
    }),
  ).toBeVisible();
});
