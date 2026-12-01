import path from "node:path";

// Vessel: the CLI installs and ships as `vessel-app` so it never replaces a real Paseo's `paseo`
// on PATH. The CLI package's own bin file keeps its upstream name.
const CLI_COMMAND_NAME = "vessel-app";

export function cliCommandFilename(platform: NodeJS.Platform): string {
  return platform === "win32" ? `${CLI_COMMAND_NAME}.cmd` : CLI_COMMAND_NAME;
}

export function resolveCliInstallSourcePath(input: {
  platform: NodeJS.Platform;
  isPackaged: boolean;
  executablePath: string;
  shimPath: string;
  appImagePath?: string | null;
}): string {
  if (input.platform === "win32") {
    return input.shimPath;
  }

  if (!input.isPackaged) {
    return input.shimPath;
  }

  if (input.platform === "darwin") {
    return input.shimPath;
  }

  if (input.platform === "linux") {
    const appImagePath = input.appImagePath?.trim();
    if (appImagePath) {
      return appImagePath;
    }
    return input.shimPath;
  }

  return input.executablePath;
}

export function resolveCliShimPath(input: {
  platform: NodeJS.Platform;
  isPackaged: boolean;
  executablePath: string;
  resolveWorkspaceCli: () => string;
}): string {
  if (!input.isPackaged) return input.resolveWorkspaceCli();

  const filename = cliCommandFilename(input.platform);
  if (input.platform === "darwin") {
    const bundle = input.executablePath.replace(/\/Contents\/MacOS\/.+$/, "");
    return path.join(bundle, "Contents", "Resources", "bin", filename);
  }
  return path.join(path.dirname(input.executablePath), "resources", "bin", filename);
}
