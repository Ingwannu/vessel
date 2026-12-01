import { describe, expect, it, vi } from "vitest";

const { checkForUpdatesMock } = vi.hoisted(() => ({ checkForUpdatesMock: vi.fn() }));

vi.mock("electron", () => ({
  app: {
    getPath: vi.fn(),
    isPackaged: false,
  },
  autoUpdater: undefined,
  BrowserWindow: {
    getAllWindows: () => [],
  },
}));

vi.mock("../settings/desktop-settings-electron.js", () => ({
  getDesktopSettingsStore: () => ({
    get: async () => ({
      releaseChannel: "stable",
      updates: { mode: "automatic" },
      notifications: { playSound: true },
      daemon: { manageBuiltInDaemon: true, keepRunningAfterQuit: true },
    }),
  }),
}));

vi.mock("electron-updater", () => ({
  autoUpdater: {
    logger: null,
    checkForUpdates: checkForUpdatesMock,
    downloadUpdate: vi.fn(),
    on: vi.fn(),
    removeListener: vi.fn(),
    quitAndInstall: vi.fn(),
  },
}));

import { APP_UPDATES_ENABLED } from "./app-updates-switch";
import { checkForAppUpdate } from "./auto-updater";

// Vessel: updates are on (app-updates-switch.ts) and come from the Vessel GitHub Releases, which only
// packaged builds can install from. auto-updater.test.ts covers the packaged update flow.
describe("desktop auto-update switch", () => {
  it("ships with updates on", () => {
    expect(APP_UPDATES_ENABLED).toBe(true);
  });

  it("never asks the release feed from an unpackaged app", async () => {
    const result = await checkForAppUpdate({
      currentVersion: "1.2.3",
      releaseChannel: "stable",
      intent: "manual",
    });

    expect(result).toMatchObject({
      hasUpdate: false,
      readyToInstall: false,
      currentVersion: "1.2.3",
      latestVersion: "1.2.3",
      errorMessage: null,
    });
    expect(checkForUpdatesMock).not.toHaveBeenCalled();
  });
});
