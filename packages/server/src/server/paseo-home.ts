import os from "node:os";
import path from "node:path";

function expandHomeDir(input: string): string {
  if (input.startsWith("~/")) {
    return path.join(os.homedir(), input.slice(2));
  }
  if (input === "~") {
    return os.homedir();
  }
  return input;
}

// Vessel: never read PASEO_HOME. A real Paseo exports it into every agent shell, so a Vessel
// CLI or daemon started there would otherwise open Paseo's home (docs/vessel/adr-0001).
export function resolvePaseoHome(env: NodeJS.ProcessEnv = process.env): string {
  const raw = env.VESSEL_APP_HOME ?? "~/.vessel-app";
  const resolved = path.resolve(expandHomeDir(raw));
  return resolved;
}
