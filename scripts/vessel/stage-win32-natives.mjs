#!/usr/bin/env node
// Prepare node_modules for a Windows desktop package built on Linux, and undo it.
//
//   node scripts/vessel/stage-win32-natives.mjs stage [--os win32] [--cpu x64]
//   node scripts/vessel/stage-win32-natives.mjs restore
//
// Why: `npm ci` on Linux installs only the Linux variants of platform-specific
// optional packages (esbuild, sharp, sherpa-onnx, msgpackr-extract), and
// electron-builder runs with `npmRebuild: false`, so a Windows package built on
// Linux would ship Linux binaries. Upstream avoids this by building on a Windows
// runner; the build host is Linux only.
//
// `stage` walks package-lock.json from packages/desktop (the tree electron-builder
// packs), fetches each target-platform package of that closure with `npm pack`,
// checks it against the lockfile integrity, and unpacks it where npm would have
// put it. Host-only packages of the closure are moved aside so they do not ship.
// `restore` reverses both. The lockfile stays the single source of versions.
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import fs from "node:fs";
import path from "node:path";

const ROOT = process.cwd();
const ROOT_PACKAGE = "packages/desktop";
const STATE_DIR = path.join(ROOT, ".vessel-win32-stage");
const STATE_FILE = path.join(STATE_DIR, "state.json");
// packages/desktop/scripts/after-pack.js deletes every bundled Claude binary
// (about 210 MB each), so fetching the Windows one would be wasted traffic.
const NOT_SHIPPED = [/^@anthropic-ai\/claude-agent-sdk-/];

function fail(message) {
  console.error(`stage-win32-natives: ${message}`);
  process.exit(1);
}

function parseArgs(argv) {
  const [command, ...rest] = argv;
  const options = { command, os: "win32", cpu: "x64" };
  for (let i = 0; i < rest.length; i += 2) {
    const key = rest[i];
    const value = rest[i + 1];
    if (key === "--os" && value) options.os = value;
    else if (key === "--cpu" && value) options.cpu = value;
    else fail(`unknown argument ${key}`);
  }
  if (command !== "stage" && command !== "restore") {
    fail("usage: stage-win32-natives.mjs stage [--os win32] [--cpu x64] | restore");
  }
  return options;
}

function readLock() {
  const lock = JSON.parse(fs.readFileSync(path.join(ROOT, "package-lock.json"), "utf8"));
  if (!lock.packages) fail("package-lock.json has no `packages` map (lockfileVersion >= 2 needed)");
  return lock.packages;
}

// Node resolution over lockfile locations: look in <dir>/node_modules for every
// ancestor of `from`, then in the root node_modules.
function resolveLocation(packages, from, name) {
  const parts = from ? from.split("/") : [];
  for (let i = parts.length; i > 0; i -= 1) {
    const candidate = `${parts.slice(0, i).join("/")}/node_modules/${name}`;
    if (packages[candidate]) return candidate;
  }
  const rootCandidate = `node_modules/${name}`;
  return packages[rootCandidate] ? rootCandidate : null;
}

function realLocation(packages, location) {
  const entry = packages[location];
  return entry?.link && entry.resolved ? entry.resolved : location;
}

function collectClosure(packages) {
  const seen = new Set();
  const queue = [ROOT_PACKAGE];
  while (queue.length > 0) {
    const location = realLocation(packages, queue.shift());
    if (seen.has(location)) continue;
    seen.add(location);
    const entry = packages[location];
    if (!entry) continue;
    const names = new Set([
      ...Object.keys(entry.dependencies ?? {}),
      ...Object.keys(entry.optionalDependencies ?? {}),
      ...Object.keys(entry.peerDependencies ?? {}),
    ]);
    for (const name of names) {
      const resolved = resolveLocation(packages, location, name);
      if (resolved) queue.push(resolved);
    }
  }
  return seen;
}

function matches(list, value) {
  if (!list || list.length === 0) return true;
  const allowed = list.filter((item) => !item.startsWith("!"));
  if (list.includes(`!${value}`)) return false;
  return allowed.length === 0 || allowed.includes(value);
}

function packageName(location) {
  const index = location.lastIndexOf("node_modules/");
  return location.slice(index + "node_modules/".length);
}

function run(command, args, options = {}) {
  const result = spawnSync(command, args, { encoding: "utf8", ...options });
  if (result.status !== 0) {
    fail(`${command} ${args.join(" ")} failed:\n${result.stdout ?? ""}${result.stderr ?? ""}`);
  }
  return result.stdout;
}

function checkIntegrity(file, integrity) {
  if (!integrity) fail(`${file}: lockfile has no integrity to check against`);
  const [algorithm, expected] = integrity.split(" ")[0].split(/-(.*)/s);
  const actual = createHash(algorithm).update(fs.readFileSync(file)).digest("base64");
  if (actual !== expected) fail(`${file}: ${algorithm} mismatch with package-lock.json`);
}

// Download `name@version` with npm, check it against the lockfile and unpack it.
// Returns the unpacked `package` directory.
function fetchPackage(name, entry) {
  const tarballs = path.join(STATE_DIR, "tarballs");
  fs.mkdirSync(tarballs, { recursive: true });
  const out = run("npm", [
    "pack",
    `${name}@${entry.version}`,
    "--json",
    "--pack-destination",
    tarballs,
  ]);
  const [{ filename }] = JSON.parse(out);
  const tarball = path.join(tarballs, filename);
  checkIntegrity(tarball, entry.integrity);
  const unpack = fs.mkdtempSync(path.join(STATE_DIR, "unpack-"));
  run("tar", ["-xzf", tarball, "-C", unpack]);
  return path.join(unpack, "package");
}

// Saved after every change, so `restore` can undo a stage that failed halfway.
function saveState(state) {
  fs.writeFileSync(STATE_FILE, `${JSON.stringify(state, null, 2)}\n`);
}

function moveAside(state, location) {
  const target = path.join(STATE_DIR, "hidden", location.replaceAll("/", "__"));
  fs.mkdirSync(path.dirname(target), { recursive: true });
  fs.renameSync(path.join(ROOT, location), target);
  state.hidden.push({ location, target });
  saveState(state);
}

// Hiding a nested host-only package lets Node (and electron-builder) fall through
// to a same-named package higher up, such as the root's @esbuild/linux-x64 of
// another esbuild version. Hide those shadowed copies as well.
function hideShadows(packages, state, location, target) {
  const name = packageName(location);
  const owner = location.slice(0, location.lastIndexOf("/node_modules/"));
  const parts = owner.split("/");
  for (let i = parts.length - 1; i >= 0; i -= 1) {
    const prefix = parts.slice(0, i).join("/");
    const candidate = prefix ? `${prefix}/node_modules/${name}` : `node_modules/${name}`;
    const entry = packages[candidate];
    if (!entry || !fs.existsSync(path.join(ROOT, candidate))) continue;
    if (matches(entry.os, target.os) && matches(entry.cpu, target.cpu)) continue;
    moveAside(state, candidate);
    console.log(`hidden ${candidate}@${entry.version} (shadowed)`);
  }
}

function isElf(file) {
  if (!fs.existsSync(file)) return false;
  const fd = fs.openSync(file, "r");
  const head = Buffer.alloc(4);
  fs.readSync(fd, head, 0, 4, 0);
  fs.closeSync(fd);
  return head.readUInt32BE(0) === 0x7f454c46;
}

// esbuild's install script overwrites its platform-neutral `bin/esbuild` launcher
// with the host binary. Put the published launcher back for a foreign target.
function restoreEsbuildLaunchers(packages, closure, state) {
  for (const location of closure) {
    if (packageName(location) !== "esbuild") continue;
    const launcher = path.join(ROOT, location, "bin", "esbuild");
    if (!isElf(launcher)) continue;
    const pristine = fetchPackage("esbuild", packages[location]);
    const relative = `${location}/bin/esbuild`;
    moveAside(state, relative);
    state.added.push(relative);
    saveState(state);
    fs.copyFileSync(path.join(pristine, "bin", "esbuild"), launcher);
    console.log(`launcher ${relative}@${packages[location].version}`);
  }
}

function stage(target) {
  if (fs.existsSync(STATE_FILE)) fail(`${STATE_FILE} exists; run restore first`);
  const packages = readLock();
  const closure = collectClosure(packages);
  const state = { ...target, added: [], hidden: [] };
  fs.mkdirSync(STATE_DIR, { recursive: true });
  saveState(state);

  for (const location of [...closure].sort()) {
    const entry = packages[location];
    if (!entry?.os && !entry?.cpu) continue;
    const forTarget = matches(entry.os, target.os) && matches(entry.cpu, target.cpu);
    const onDisk = fs.existsSync(path.join(ROOT, location));
    const name = packageName(location);
    if (forTarget && !onDisk && !NOT_SHIPPED.some((pattern) => pattern.test(name))) {
      const unpacked = fetchPackage(name, entry);
      fs.mkdirSync(path.dirname(path.join(ROOT, location)), { recursive: true });
      state.added.push(location);
      saveState(state);
      fs.renameSync(unpacked, path.join(ROOT, location));
      console.log(`added  ${location}@${entry.version}`);
    } else if (!forTarget && onDisk) {
      moveAside(state, location);
      console.log(`hidden ${location}@${entry.version}`);
      hideShadows(packages, state, location, target);
    }
  }
  if (target.os !== process.platform) restoreEsbuildLaunchers(packages, closure, state);
  console.log(
    `closure ${closure.size} packages; added ${state.added.length}; hidden ${state.hidden.length}`,
  );
}

// Undo in reverse order: a replaced file is removed before its original comes back.
function restore() {
  if (!fs.existsSync(STATE_FILE)) {
    console.log("nothing staged");
    return;
  }
  const state = JSON.parse(fs.readFileSync(STATE_FILE, "utf8"));
  for (const location of state.added) {
    fs.rmSync(path.join(ROOT, location), { recursive: true, force: true });
  }
  for (const { location, target } of state.hidden.toReversed()) {
    fs.renameSync(target, path.join(ROOT, location));
  }
  fs.rmSync(STATE_DIR, { recursive: true, force: true });
  console.log(`removed ${state.added.length}; restored ${state.hidden.length}`);
}

const cli = parseArgs(process.argv.slice(2));
if (cli.command === "stage") stage(cli);
else restore();
