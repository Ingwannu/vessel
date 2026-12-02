// The sidebar's usage summary at the sidebar's width (Paseo's
// usage/sidebar-item.tsx; the coordinator's P2 r3 verdict): the line packs
// its items from the left with Paseo's gaps (12 between sources, 6 after a
// mark, 8 between windows), and three sources fit whole at 240. The kit
// gallery's specimen holds the row, since the e2e fleet has no saved login.
import { cpSync, mkdirSync } from "node:fs";
import { join } from "node:path";

import { expect, type Page, test } from "@playwright/test";

import { loadEnv } from "./fleet";
import { acknowledgePreference, launchUi, openUi } from "./open";
import { ALPHA_REPORT, installSidebarUsageCache } from "./sidebar-usage-cache";

test("three sources fit the sidebar's usage line at 240, packed from the left", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  const { origin } = await launchUi(page);
  await page.goto(`${origin}/kit`);
  const box = page.getByTestId("sidebar-usage-240");
  const line = box.locator(".side-usage-line");
  await expect(line.locator(".side-usage-percent")).toHaveCount(4);
  const fits = await line.evaluate((element) => {
    const row = element.getBoundingClientRect();
    const items = Array.from(element.children, (child) =>
      child.getBoundingClientRect(),
    );
    return {
      whole: element.scrollWidth <= element.clientWidth,
      inside: items.every((item) => item.right <= row.right + 0.5),
      starts: items.map((item) => item.left - row.left),
      ends: items.map((item) => item.right - row.left),
    };
  });
  expect(fits.whole).toBe(true);
  expect(fits.inside).toBe(true);
  // mark, 12%, mark, 12%, mark, 91%, 70%: each item starts at the last
  // one's end plus Paseo's gap, so nothing is spread across the row.
  const gaps = fits.starts
    .slice(1)
    .map((start, index) => start - (fits.ends[index] ?? 0));
  expect(gaps).toHaveLength(6);
  [6, 12, 6, 12, 6, 8].forEach((gap, index) => {
    expect(gaps[index]).toBeCloseTo(gap, 0);
  });
});

async function openUsageOptions(page: Page): Promise<void> {
  await page.getByRole("link", { name: "Settings", exact: true }).click();
  await page.getByRole("link", { name: "Usage", exact: true }).click();
  await page
    .getByRole("button", { name: "Usage options", exact: true })
    .click();
}

test("sidebar Usage polls cached pins while shown and keeps the explicit opt-out on reopen", async ({
  page,
}, testInfo) => {
  // Copy only the fake fleet's book into a separate preferences home.
  const root = testInfo.outputPath("sidebar-usage-home");
  mkdirSync(root, { recursive: true });
  cpSync(join(loadEnv().root, "config"), join(root, "config"), {
    recursive: true,
  });
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.clock.install();
  const cache = await installSidebarUsageCache(page);
  await openUi(page, root);

  const summary = page.getByRole("button", { name: "Open usage", exact: true });
  const percentages = summary.locator(".side-usage-line .side-usage-percent");
  const modal = page.getByRole("dialog", { name: "Usage", exact: true });
  await expect(percentages).toHaveText([/^31%/, /^20%/, /^86%/]);
  await expect(modal).toHaveCount(0);

  const prior = cache.reads.length;
  cache.setWeekly(47);
  await page.clock.fastForward(300_000);
  await expect(percentages).toHaveText([/^47%/, /^20%/, /^86%/]);
  expect(cache.reads.length).toBe(prior + 1);
  await expect(modal).toHaveCount(0);

  const toggleSidebar = (shown: boolean) =>
    acknowledgePreference(
      page,
      () => page.keyboard.press("Control+b"),
      (values) => values.layout.sidebar === (shown ? "shown" : "hidden"),
    );
  await toggleSidebar(false);
  await expect(summary).toHaveCount(0);
  const hidden = cache.reads.length;
  await page.clock.fastForward(300_000);
  expect(cache.reads.length).toBe(hidden);
  await toggleSidebar(true);
  await expect(percentages).toHaveText([/^47%/, /^20%/, /^86%/]);

  await openUsageOptions(page);
  const sidebarSwitch = page.getByRole("switch", {
    name: "Summary in sidebar",
    exact: true,
  });
  await expect(sidebarSwitch).toHaveAttribute("aria-checked", "true");
  await acknowledgePreference(
    page,
    () =>
      page.getByRole("button", { name: "Move Fixture Beta to first" }).click(),
    (values) => values.usage.card_order[0] === "beta:fixture",
  );
  await expect(percentages).toHaveText([/^86%/, /^47%/, /^20%/]);

  const alpha = page.getByRole("switch", { name: "Show Fixture Alpha" });
  await acknowledgePreference(
    page,
    () => alpha.click(),
    (values) => values.usage.card_visibility[ALPHA_REPORT] === false,
  );
  await expect(percentages).toHaveText([/^86%/]);
  await acknowledgePreference(
    page,
    () => alpha.click(),
    (values) => values.usage.card_visibility[ALPHA_REPORT] === true,
  );
  await expect(percentages).toHaveText([/^86%/, /^47%/, /^20%/]);

  await acknowledgePreference(
    page,
    () => sidebarSwitch.click(),
    (values) => !values.sidebar.usage,
  );
  await expect(summary).toHaveCount(0);
  await openUi(page, root);
  await openUsageOptions(page);
  await expect(sidebarSwitch).toHaveAttribute("aria-checked", "false");
  await expect(summary).toHaveCount(0);
  await expect(modal).toHaveCount(0);
  expect(cache.reads.every(Boolean)).toBe(true);
});
