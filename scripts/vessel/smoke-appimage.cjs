#!/usr/bin/env node
// Launch the built AppImage file under xvfb with upstream's packaged-app smoke.
//
//   node scripts/vessel/smoke-appimage.cjs <release-dir>
//
// Why: the after-pack smoke launches the unpacked folder, not the AppImage a user
// downloads. Upstream's linux-artifact-smoke.js covers the AppImage too, but it
// first installs the deb into /opt, which needs root; the build account has
// none. The expected sandbox state follows the host, as in upstream CI: the
// launcher keeps Chromium's sandbox only where unprivileged user namespaces work.
const { execFileSync, spawnSync } = require("node:child_process");
const fs = require("node:fs");
const os = require("node:os");
const path = require("node:path");

const { smokePackagedDesktopApp } = require("../../packages/desktop/e2e/packaged-app-smoke.js");

async function main() {
  const release = path.resolve(process.argv[2] ?? "packages/desktop/release");
  const images = fs.readdirSync(release).filter((file) => file.endsWith(".AppImage"));
  if (images.length !== 1) throw new Error(`Expected one .AppImage in ${release}: ${images}`);
  const appImage = path.join(release, images[0]);
  const extracted = fs.mkdtempSync(path.join(os.tmpdir(), "vessel-appimage-"));
  try {
    fs.chmodSync(appImage, 0o755);
    execFileSync(appImage, ["--appimage-extract"], { cwd: extracted, stdio: "ignore" });
    const appDir = path.join(extracted, "squashfs-root");
    for (const entry of fs.readdirSync(appDir).filter((file) => file.endsWith(".desktop"))) {
      if (/^Exec=.*--no-sandbox/m.test(fs.readFileSync(path.join(appDir, entry), "utf8"))) {
        throw new Error(`${entry} bypasses the runtime sandbox policy`);
      }
    }
    const probe = spawnSync("unshare", ["--user", "--map-root-user", "--net", "true"]);
    const userNamespaces = probe.status === 0;
    console.log(`unprivileged user namespaces: ${userNamespaces ? "available" : "restricted"}`);
    await smokePackagedDesktopApp({
      appPath: appDir,
      executablePath: appImage,
      launchArgs: ["--appimage-extract-and-run"],
      expectedSandbox: userNamespaces,
    });
  } finally {
    fs.rmSync(extracted, { recursive: true, force: true });
  }
}

main().catch((error) => {
  console.error(error);
  process.exitCode = 1;
});
