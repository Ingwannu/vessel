#!/usr/bin/env node
// Check that an unpacked desktop app only carries native binaries for its platform.
//
//   node scripts/vessel/check-native-binaries.mjs <unpacked-app-dir> <linux|win32>
//
// Why: the Windows package is cross-built on Linux (see stage-win32-natives.mjs),
// so a missed platform package would ship a Linux `.node` file that only fails
// when a Windows user starts the app. Reading magic bytes catches that at build
// time without a Windows host. Fails when a native file has another platform's
// format, or when a package that ships `.node` files has none for the target.
import fs from "node:fs";
import path from "node:path";

const [appDir, platform] = process.argv.slice(2);
const FORMAT = { linux: "elf", win32: "pe" };
if (!appDir || !FORMAT[platform]) {
  console.error("usage: check-native-binaries.mjs <unpacked-app-dir> <linux|win32>");
  process.exit(2);
}
const resources = path.join(appDir, "resources");
if (!fs.existsSync(resources)) {
  console.error(`check-native-binaries: ${resources} does not exist`);
  process.exit(1);
}

function formatOf(file) {
  const fd = fs.openSync(file, "r");
  const head = Buffer.alloc(4);
  const read = fs.readSync(fd, head, 0, 4, 0);
  fs.closeSync(fd);
  if (read >= 4 && head.readUInt32BE(0) === 0x7f454c46) return "elf";
  if (read >= 2 && head[0] === 0x4d && head[1] === 0x5a) return "pe";
  if (read >= 4 && [0xfeedfacf, 0xcffaedfe, 0xcafebabe].includes(head.readUInt32BE(0))) {
    return "macho";
  }
  return null;
}

// The package directory that owns a file: the segment after the last node_modules.
function owningPackage(relative) {
  const parts = relative.split(path.sep);
  const index = parts.lastIndexOf("node_modules");
  if (index < 0) return null;
  const name = parts[index + 1]?.startsWith("@")
    ? `${parts[index + 1]}/${parts[index + 2]}`
    : parts[index + 1];
  return name ?? null;
}

const expected = FORMAT[platform];
const counts = {};
const foreign = [];
const nodeAddons = new Map();
for (const entry of fs.readdirSync(resources, { recursive: true, withFileTypes: true })) {
  if (!entry.isFile()) continue;
  const file = path.join(entry.parentPath, entry.name);
  const format = formatOf(file);
  if (!format) continue;
  const relative = path.relative(resources, file);
  counts[format] = (counts[format] ?? 0) + 1;
  if (format !== expected) foreign.push(`${format}\t${relative}`);
  if (entry.name.endsWith(".node")) {
    const owner = owningPackage(relative) ?? "(outside node_modules)";
    const formats = nodeAddons.get(owner) ?? new Set();
    formats.add(format);
    nodeAddons.set(owner, formats);
  }
}

const missing = [...nodeAddons].filter(([, formats]) => !formats.has(expected));
console.log(`platform ${platform}: ${JSON.stringify(counts)} binary files under ${resources}`);
for (const [owner, formats] of [...nodeAddons].sort()) {
  console.log(`addon\t${owner}\t${[...formats].join(",")}`);
}
for (const line of foreign) console.log(`FOREIGN\t${line}`);
for (const [owner] of missing) console.log(`MISSING\t${owner} has no ${expected} .node file`);
process.exit(foreign.length > 0 || missing.length > 0 ? 1 : 0);
