import { execFileSync } from "node:child_process";
import { mkdtempSync, readdirSync } from "node:fs";
import { basename, join } from "node:path";

import { expect, test } from "@playwright/test";

import { loadEnv } from "./fleet";
import { openUi } from "./open";

test("New directory stays empty until external Git init and Refresh keeps the project", async ({
  page,
}) => {
  const parent = mkdtempSync(join(loadEnv().root, "project-directory-"));
  const project = `${basename(parent)}-notes`;
  const folder = join(parent, project);
  const origin = await openUi(page);
  const settings = `${origin}/settings/projects?machine=laptop`;
  await page.goto(settings);
  await page.getByRole("button", { name: "Add project" }).last().click();
  const sheet = page.getByRole("dialog", { name: "Add project", exact: true });
  await sheet.getByRole("radio", { name: "New folder", exact: true }).click();
  const destination = sheet.getByRole("textbox", {
    name: "Destination directory",
  });
  const field = sheet.getByRole("textbox", { name: "Directory name" });
  await destination.fill(parent);
  await field.fill("..");
  await field.press("Enter");
  await expect(sheet.getByText("Enter a directory name")).toBeVisible();
  await field.fill(project);
  await field.press("ControlOrMeta+1");
  await expect(
    sheet.getByRole("radio", { name: "Existing", exact: true }),
  ).toBeChecked();
  await sheet
    .getByRole("textbox", { name: /Search directories/ })
    .press("ControlOrMeta+3");
  await expect(destination).toHaveValue(parent);
  await expect(field).toHaveValue(project);
  await field.press("Enter");
  await expect(sheet).toBeHidden();
  await expect(page.getByRole("combobox", { name: "Project" })).toHaveText(
    new RegExp(project),
  );
  expect(readdirSync(folder)).toEqual([]);

  await page.goto(settings);
  const projects = page.getByRole("list", { name: "Projects" });
  const projectRow = projects.getByRole("listitem").filter({
    has: page.getByRole("button", { name: project, exact: true }),
  });
  await expect(projectRow).toHaveCount(1);
  await expect(projectRow).toContainText("no git");
  execFileSync("git", ["init", "--quiet", "--initial-branch=main"], {
    cwd: folder,
    env: {
      ...process.env,
      GIT_CONFIG_NOSYSTEM: "1",
      GIT_CONFIG_GLOBAL: "/dev/null",
    },
  });
  await page.getByRole("button", { name: "Refresh projects" }).click();
  await expect(projectRow).toHaveCount(1);
  await expect(projectRow).toContainText("main");
  await expect(projectRow).not.toContainText("no git");
});
