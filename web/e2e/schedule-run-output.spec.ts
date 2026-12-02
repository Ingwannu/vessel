import { expect, test } from "@playwright/test";
import { SCHEDULE_RUN_OUTPUT_PROTOCOL } from "../src/wire/proto";
import { loadEnv } from "./fleet";
import { cli } from "./fleet-home";
import { openUi } from "./open";

test("opens the exact scheduled reply from the original host", async ({
  page,
}) => {
  test.skip(
    !assigned(SCHEDULE_RUN_OUTPUT_PROTOCOL),
    "Output needs its assigned protocol.",
  );
  const env = loadEnv();
  const onLaptop = (...args: string[]) =>
    cli(env, ["--node", "laptop", ...args]);
  const title = "Retained run output fixture";
  onLaptop(
    "schedule",
    "create",
    "--name",
    title,
    "--harness",
    "claude",
    "--every",
    "1d",
    "--prompt",
    "plain",
  );
  try {
    expect(onLaptop("schedule", "run", title)).toContain("#1");
    await expect
      .poll(() => onLaptop("schedule", "logs", title, "--json"))
      .toContain("echo: plain");
    await openUi(page);
    await page.getByRole("link", { name: "Schedules", exact: true }).click();
    const row = page.getByRole("listitem").filter({ hasText: title });
    await row.getByRole("button", { name: `View runs for ${title}` }).click();
    const history = page.getByRole("dialog", { name: `${title} runs` });
    await history.getByRole("button", { name: "Run 1", exact: true }).click();
    await expect(
      history.getByRole("region", { name: "Run output" }),
    ).toHaveText("echo: plain");
    await history.getByRole("button", { name: "Back to runs" }).click();
    await expect(
      history.getByRole("region", { name: "Run output" }),
    ).toHaveCount(0);
  } finally {
    onLaptop("schedule", "delete", title);
  }
});

function assigned(floor: number | null): boolean {
  return floor !== null;
}
