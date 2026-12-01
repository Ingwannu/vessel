#!/usr/bin/env node
// Count a vitest run from its JSON report and decide whether its failures are known.
//
//   node scripts/vessel/vitest-report.mjs --name STEP --workspace @getpaseo/x \
//     --known scripts/vessel/known-failures.txt --tsv OUT/tests.tsv --log STEP.log REPORT.json RC
//
// Exits 0 when vitest passed, or when every failed test is listed in the known
// failures file, every failed file has failed tests (no load error), and the log
// shows no unhandled error. Exits RC otherwise. Appends one line to the TSV:
// step, total, passed, failed, skipped, known.
//
// Why: a few upstream tests depend on the host (kernel timestamp granularity) and
// fail on the build host for reasons outside the fork. Listing them by exact name keeps the
// run green without hiding a new failure in the same file.
import fs from "node:fs";
import path from "node:path";

function parseArgs(argv) {
  const parsed = { positional: [] };
  for (let i = 0; i < argv.length; i += 1) {
    if (argv[i].startsWith("--")) {
      parsed[argv[i].slice(2)] = argv[i + 1];
      i += 1;
    } else {
      parsed.positional.push(argv[i]);
    }
  }
  return parsed;
}

// Lines: `<workspace> | <file relative to the workspace> > <full test name> | <reason>`.
function readKnown(file, workspace) {
  if (!file || !fs.existsSync(file)) return new Set();
  const known = new Set();
  for (const line of fs.readFileSync(file, "utf8").split("\n")) {
    if (!line.trim() || line.startsWith("#")) continue;
    const [owner, test] = line.split(" | ").map((part) => part.trim());
    if (owner === workspace && test) known.add(test);
  }
  return known;
}

function workspaceDir(workspace) {
  const root = process.cwd();
  const { workspaces = [] } = JSON.parse(fs.readFileSync(path.join(root, "package.json"), "utf8"));
  for (const dir of workspaces) {
    const manifest = path.join(root, dir, "package.json");
    if (!fs.existsSync(manifest)) continue;
    const { name } = JSON.parse(fs.readFileSync(manifest, "utf8"));
    if (name === workspace) return path.join(root, dir);
  }
  return root;
}

const args = parseArgs(process.argv.slice(2));
const [reportFile, rcText] = args.positional;
const rc = Number(rcText ?? 1);
if (!reportFile || !fs.existsSync(reportFile)) {
  console.log(`vitest-report: no JSON report at ${reportFile}`);
  process.exit(rc || 1);
}

const report = JSON.parse(fs.readFileSync(reportFile, "utf8"));
const known = readKnown(args.known, args.workspace);
const base = workspaceDir(args.workspace);
const failedTests = [];
const loadErrors = [];
for (const file of report.testResults ?? []) {
  const relative = path.relative(base, file.name);
  const failed = (file.assertionResults ?? []).filter((test) => test.status === "failed");
  if (file.status === "failed" && failed.length === 0) loadErrors.push(relative);
  for (const test of failed) failedTests.push(`${relative} > ${test.fullName}`);
}
const unknown = failedTests.filter((test) => !known.has(test));
const log = args.log && fs.existsSync(args.log) ? fs.readFileSync(args.log, "utf8") : "";
const unhandled = /Unhandled (Error|Rejection)/.test(log);
const skipped = (report.numPendingTests ?? 0) + (report.numTodoTests ?? 0);
const knownCount = failedTests.length - unknown.length;

console.log(
  `vitest-report ${args.name}: total ${report.numTotalTests} passed ${report.numPassedTests}` +
    ` failed ${report.numFailedTests} skipped ${skipped} known ${knownCount}`,
);
for (const test of failedTests) console.log(`${known.has(test) ? "KNOWN  " : "FAILED "} ${test}`);
for (const file of loadErrors) console.log(`LOAD-ERROR ${file}`);
if (unhandled) console.log("UNHANDLED errors are reported in the vitest output");
if (args.tsv) {
  const row = [args.name, report.numTotalTests, report.numPassedTests, report.numFailedTests];
  fs.appendFileSync(args.tsv, `${[...row, skipped, knownCount].join("\t")}\n`);
}

if (rc === 0) process.exit(0);
const onlyKnown = failedTests.length > 0 && unknown.length === 0;
process.exit(onlyKnown && loadErrors.length === 0 && !unhandled ? 0 : rc);
