// Use the pinned fork SDK to arrange inputs and independently read outcomes.
// Only the notification trigger intentionally writes after UI driving begins.
import assert from "node:assert/strict";
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { randomUUID } from "node:crypto";

const [fork, daemonHome, endpoint, manifestPath, operation, ...args] = process.argv.slice(2);
const source = (path) => pathToFileURL(join(fork, path)).href;
const { createHostClient } = await import(source("packages/client/dist/node/index.js"));
const { readLocalCredentialForTarget } = await import(
  source("packages/server/dist/server/server/daemon-instance.js")
);
const client = createHostClient(endpoint, {
  clientId: randomUUID(),
  clientType: "cli",
  capabilities: { all_providers: true },
  connectTimeoutMs: 8000,
  reconnect: { enabled: false },
  ...(operation === "unauthorized" ? {} : {
    localCredential: () => readLocalCredentialForTarget(daemonHome, endpoint) ?? undefined,
  }),
});
const state = () => JSON.parse(readFileSync(manifestPath, "utf8"));
const pluginId = "vessel-gate-fixture";

async function waitFor(assertion) {
  const deadline = Date.now() + 8000;
  while (!(await assertion())) {
    assert.ok(Date.now() < deadline, "fixture observation timed out");
    await new Promise((resolve) => setTimeout(resolve, 140));
  }
}

async function seed() {
  const [repo] = args;
  const project = (await client.addProject(repo)).project;
  assert.ok(project?.projectId);
  const workspace = (await client.createWorkspace({
    source: { kind: "directory", path: repo, projectId: project.projectId },
    title: "Gate Workshop",
  })).workspace;
  assert.ok(workspace?.id);
  writeFileSync(manifestPath, JSON.stringify({
    projectId: project.projectId, workspaceId: workspace.id, repo,
  }));
}

async function seedAgent(info) {
  const agent = await client.createAgent({
    workspaceId: info.workspaceId,
    config: {
      provider: "mock",
      cwd: info.repo,
      title: "Gate Dialogue",
      providerOptions: {
        mockAssistantResponses: ["Gate History Reply", "Gate Live Reply"],
        mockAssistantResponse: "Gate Fixture Reply",
      },
    },
    initialPrompt: "Gate History Prompt",
  });
  await waitFor(async () => {
    const { entries } = await client.fetchAgentTimeline(agent.id, { limit: 50 });
    return entries.some(({ item }) => item.type === "assistant_message" && item.text === "Gate History Reply");
  });
  writeFileSync(manifestPath, JSON.stringify({ ...info, agentId: agent.id }));
}

async function seedSchedule(info) {
  const schedule = (await client.scheduleCreate({
    name: "Gate Schedule",
    prompt: "Gate Cron Prompt",
    cadence: { type: "cron", expression: "0 0 1 1 *", timezone: "UTC" },
    target: { type: "agent", agentId: info.agentId },
    runOnCreate: false,
  })).schedule;
  assert.ok(schedule?.id);
  writeFileSync(manifestPath, JSON.stringify({ ...info, scheduleId: schedule.id }));
}

async function seedSettings() {
  await client.patchDaemonConfig({
    autoArchiveAfterMerge: false,
    agentProfiles: [
      { id: "gate-profile", name: "Gate Profile", provider: "mock", notes: "keep me" },
      { id: "gate-second", name: "Second Profile", provider: "mock" },
    ],
  });
}

async function seedPlugin(plugin) {
  await client.patchDaemonConfig({ pluginsEnabled: true });
  const installed = await client.installDirectoryPlugin(plugin, pluginId);
  assert.equal(installed.id, pluginId);
  await waitFor(async () => (await client.listPlugins()).some(
    (entry) => entry.id === pluginId && entry.status === "running",
  ));
}

async function seedHost(peer) {
  await client.addHost({ connection: peer, label: "Gate Remote Host" });
  await waitFor(async () => (await client.listHosts()).hosts.some(
    (entry) => entry.label === "Gate Remote Host" && entry.status === "online" && entry.serverId,
  ));
}

async function observe(info) {
  switch (operation) {
    case "seed-agent":
      return seedAgent(info);
    case "seed-schedule":
      return seedSchedule(info);
    case "seed-settings":
      return seedSettings();
    case "seed-plugin":
      return seedPlugin(args[0]);
    case "seed-host":
      return seedHost(args[0]);
    case "settings": {
      const { config } = await client.getDaemonConfig();
      assert.ok(args[0] === "true" || args[0] === "false");
      assert.equal(config.autoArchiveAfterMerge, args[0] === "true");
      return;
    }
    case "profile": {
      const { config } = await client.getDaemonConfig();
      const profile = config.agentProfiles?.find(({ id }) => id === "gate-profile");
      assert.equal(profile?.name, "Gate Renamed");
      assert.equal(profile?.notes, "keep me");
      assert.ok(config.agentProfiles?.some(({ id, name }) => id === "gate-second" && name === "Second Profile"));
      return;
    }
    case "history": {
      const { entries } = await client.fetchAgentTimeline(info.agentId, { limit: 50 });
      const has = (type, text) => entries.some(({ item }) => item.type === type && item.text === text);
      assert.ok(has("user_message", "Gate History Prompt"));
      assert.ok(has("assistant_message", "Gate History Reply"));
      return;
    }
    case "timeline": {
      const { entries } = await client.fetchAgentTimeline(info.agentId, { limit: 50 });
      const has = (type, text) => entries.some(({ item }) => item.type === type && item.text === text);
      assert.ok(has("user_message", "Gate History Prompt"));
      assert.ok(has("assistant_message", "Gate History Reply"));
      assert.ok(has("user_message", "Gate Live Prompt"));
      assert.ok(has("assistant_message", "Gate Live Reply"));
      return;
    }
    case "terminal": {
      const { terminals } = await client.listTerminals(info.repo, undefined, { workspaceId: info.workspaceId });
      assert.ok(terminals.length > 0);
      for (const terminal of terminals) {
        const { lines } = await client.captureTerminal(terminal.id, { stripAnsi: true });
        if (lines.some((line) => line.trim() === "Gate Terminal Output")) return;
      }
      assert.fail("terminal capture omitted the output sentinel");
      return;
    }
    case "schedule": {
      const { schedules } = await client.scheduleList();
      const schedule = schedules.find(({ id }) => id === info.scheduleId);
      assert.equal(schedule?.status, args[0]);
      return;
    }
    case "notification":
      await client.sendAgentMessage(info.agentId, "Emit a synthetic turn failure");
      return;
    case "usage": {
      const { reports } = await client.listUsageReports();
      const expected = { primary: 23, secondary: args[0] === "refreshed" ? 41 : 37 };
      for (const [key, usedPct] of Object.entries(expected)) {
        const entry = reports.find(({ id }) => id === `gate-meter:${key}`);
        assert.equal(entry?.report?.windows?.[0]?.usedPct, usedPct);
      }
      return;
    }
    case "plugin": {
      const plugin = (await client.listPlugins()).find(({ id }) => id === pluginId);
      assert.equal(plugin?.status, "running");
      const entries = await client.getPluginLogs(pluginId);
      assert.ok(entries.some((entry) => JSON.stringify(entry).includes("Gate Plugin Startup")));
      return;
    }
    default:
      throw new Error("Unknown gate SDK operation");
  }
}

try {
  if (operation === "unauthorized") {
    await assert.rejects(client.connect(), /password.required|required.password/i);
  } else {
    await client.connect();
    if (operation === "identity") {
      const { serverId, hostname } = client.getLastServerInfoMessage();
      assert.ok(typeof hostname === "string" && hostname.length > 0);
      assert.equal(serverId, readFileSync(join(daemonHome, "server-id"), "utf8").trim());
      process.stdout.write(JSON.stringify({ serverId, hostname }));
    } else if (operation === "seed") {
      await seed();
    } else if (operation === "peer") {
      assert.ok((await client.addProject(args[0])).project?.projectId);
    } else {
      await observe(state());
    }
  }
} finally {
  await client.close();
}
