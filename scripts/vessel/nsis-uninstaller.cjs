#!/usr/bin/env node
// Stand-in for `wine <installer>` in electron-builder's NSIS step on Linux.
//
//   ELECTRON_BUILDER_WINE_TOOLSET_DIR=<dir whose bin/wine runs this file> electron-builder --win nsis
//
// electron-builder builds a throwaway installer whose only job, when run, is to write
// the uninstaller next to itself, and runs it under wine. That installer is 32-bit:
// Ubuntu's wine 9 on the build host has no WoW64 without i386 multiarch, and electron-builder's
// own wine 11 bundle (toolsets.wine 1.0.1) ships without its Windows-side DLLs. On
// macOS electron-builder skips wine and reads the uninstaller out of the installer
// with UninstallerReader; this file does the same on Linux.
//
// Pinned to electron-builder 26.18.0 internals: the module path below and the output
// name `<installer without "exe">__uninstaller.exe` (NsisTarget.js). If an upgrade
// moves either, the NSIS step fails because the uninstaller is missing, never silently.
const path = require("node:path");

const { UninstallerReader } = require("app-builder-lib/out/targets/nsis/nsisUtil");

const args = process.argv.slice(2);
const installer = args[0];
if (args.length !== 1 || !installer.toLowerCase().endsWith(".exe")) {
  console.error(`nsis-uninstaller: expected one installer .exe, got: ${args.join(" ")}`);
  process.exit(2);
}
const uninstaller = path.join(
  path.dirname(installer),
  `${path.basename(installer, "exe")}__uninstaller.exe`,
);

UninstallerReader.exec(installer, uninstaller)
  .then(() => {
    console.log(`nsis-uninstaller: wrote ${uninstaller}`);
    return undefined;
  })
  .catch((error) => {
    console.error(error);
    process.exitCode = 1;
  });
