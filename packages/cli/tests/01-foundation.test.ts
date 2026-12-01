#!/usr/bin/env npx zx

/**
 * Phase 1: Foundation Tests
 *
 * Tests basic CLI functionality that doesn't require a daemon:
 * - vessel-app --version outputs version
 * - vessel-app --help shows commands
 */

import { $ } from "zx";

$.verbose = false;

console.log("📋 Phase 1: Foundation Tests\n");

// Test 1.1: --version outputs version
console.log("  Testing vessel-app --version...");
const versionResult = await $`vessel-app --version`.nothrow();
if (versionResult.exitCode !== 0) {
  console.error("  ❌ vessel-app --version failed with exit code", versionResult.exitCode);
  console.error("     stderr:", versionResult.stderr);
  process.exit(1);
}
const versionOutput = versionResult.stdout.trim();
if (!versionOutput.match(/\d+\.\d+\.\d+/)) {
  console.error("  ❌ vessel-app --version output does not contain version number");
  console.error("     output:", versionOutput);
  process.exit(1);
}
console.log("  ✅ vessel-app --version outputs:", versionOutput);

// Test 1.2: --help shows commands
console.log("  Testing vessel-app --help...");
const helpResult = await $`vessel-app --help`.nothrow();
if (helpResult.exitCode !== 0) {
  console.error("  ❌ vessel-app --help failed with exit code", helpResult.exitCode);
  console.error("     stderr:", helpResult.stderr);
  process.exit(1);
}
const helpOutput = helpResult.stdout;

// Check for expected sections in help output
const expectedTerms = ["agent", "daemon", "Usage", "Options", "Commands"];
const missingTerms = expectedTerms.filter((term) => !helpOutput.includes(term));
if (missingTerms.length > 0) {
  console.error("  ❌ vessel-app --help missing expected terms:", missingTerms.join(", "));
  console.error("     output:", helpOutput);
  process.exit(1);
}
console.log("  ✅ vessel-app --help shows commands");

console.log("\n✅ Phase 1: Foundation Tests PASSED");
