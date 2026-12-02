// Check restoration against the live directory, including changes made while
// the tree is mounted and a new browser document with no directory cache.
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { basename, join } from "node:path";

import { expect, test } from "@playwright/test";

import { loadEnv } from "./fleet";
import { openUi } from "./open";
import { openPanelTab, startInShop } from "./shop";

test("Files restores expanded folders and refreshes visible entries with hidden names off", async ({
  page,
}) => {
  const root = mkdtempSync(
    join(loadEnv().root, "repos", "shop", "explorer-layout-"),
  );
  const child = join(root, "nested");
  const created = `${root}-created`;
  try {
    mkdirSync(child);
    writeFileSync(join(child, ".private-note"), "draft");
    await openUi(page);
    await startInShop(page, "Local", "Browse the workspace tree");
    await expect(page).toHaveURL(/\/sessions\/[^/]+\/[^/]+$/);
    await openPanelTab(page, "Files");
    const tree = page.getByRole("region", { name: "Files" });
    const outer = tree.getByRole("button", {
      name: basename(root),
      exact: true,
    });
    const inner = tree.getByRole("button", { name: "nested", exact: true });
    const dotfile = tree.getByRole("button", {
      name: ".private-note",
      exact: true,
    });
    const hidden = page.getByRole("button", {
      name: "Show hidden files",
      exact: true,
    });
    await outer.click();
    await inner.click();
    await expect(dotfile).toBeVisible();
    await hidden.click();
    await expect(dotfile).toHaveCount(0);
    await expect(
      tree.getByText("No visible files.", { exact: true }),
    ).toBeVisible();

    writeFileSync(join(child, "after-refresh.md"), "new");
    const added = tree.getByRole("button", {
      name: "after-refresh.md",
      exact: true,
    });
    await page.getByRole("button", { name: "Refresh files" }).click();
    await expect(added).toBeVisible();
    await page.reload();
    await expect(inner).toHaveAttribute("aria-expanded", "true");
    await expect(added).toBeVisible();
    await expect(hidden).toHaveAttribute("aria-pressed", "false");
    await expect(dotfile).toHaveCount(0);
    await hidden.click();
    await expect(dotfile).toBeVisible();
    await page.getByRole("button", { name: "New folder", exact: true }).click();
    await tree
      .getByRole("textbox", { name: "Folder name" })
      .fill(basename(created));
    await page.keyboard.press("Enter");
    await expect(
      tree.getByRole("button", { name: basename(created), exact: true }),
    ).toBeVisible();
  } finally {
    rmSync(created, { recursive: true, force: true });
    rmSync(root, { recursive: true, force: true });
  }
});
