// Use the pinned Vessel SDK and mock harness. The desktop must fetch real data
// from an authenticated daemon, with different history on both URI targets.
import assert from "node:assert/strict";
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { randomUUID } from "node:crypto";

const [fork, home, repo, output, projectName] = process.argv.slice(2);
const source = (file) => pathToFileURL(join(fork, file)).href;
const { createHostClient } = await import(source("packages/client/dist/node/index.js"));
const { readLocalCredentialForTarget } = await import(
  source("packages/server/dist/server/server/daemon-instance.js")
);
const endpoint = "127.0.0.1:7767";
const sdkClientIds = { unauthorized: randomUUID(), seed: randomUUID() };
const options = (clientId) => ({
  clientId,
  clientType: "cli",
  capabilities: { all_providers: true },
  connectTimeoutMs: 8000,
  reconnect: { enabled: false },
});
const unauthorized = createHostClient(endpoint, options(sdkClientIds.unauthorized));
try {
  await assert.rejects(unauthorized.connect(), /password.required|required.password/i);
} finally {
  await unauthorized.close();
}
const client = createHostClient(endpoint, {
  ...options(sdkClientIds.seed),
  localCredential: () => readLocalCredentialForTarget(home, endpoint) ?? undefined,
});
try {
  await client.connect();
  const { serverId } = client.getLastServerInfoMessage();
  assert.equal(serverId, readFileSync(join(home, "server-id"), "utf8").trim());
  const project = (await client.addProject(repo)).project;
  assert.ok(project?.projectId);
  // The clickable project label must be distinct from the path drawn below it.
  await client.renameProject(project.projectId, projectName);
  const workspace = (await client.createWorkspace({
    source: { kind: "directory", path: repo, projectId: project.projectId },
    title: "Vessel Fixture Workshop",
  })).workspace;
  assert.ok(workspace?.id);
  const routes = [];
  for (const variant of ["Cold", "Warm"]) {
    const marker = `Vessel ${variant} History`;
    const agent = await client.createAgent({
      workspaceId: workspace.id,
      config: {
        provider: "mock",
        cwd: repo,
        title: `Vessel ${variant} Agent`,
        providerOptions: { mockAssistantResponses: [marker] },
      },
      initialPrompt: `Fixture ${variant} Prompt`,
    });
    const deadline = Date.now() + 12_000;
    for (;;) {
      const { entries } = await client.fetchAgentTimeline(agent.id, { limit: 50 });
      if (entries.some(({ item }) => item.type === "assistant_message" && item.text === marker)) {
        break;
      }
      assert.ok(Date.now() < deadline, "fixture history never appeared");
      await new Promise((resolve) => setTimeout(resolve, 140));
    }
    routes.push({
      marker,
      uri: `vessel-gpui://h/${encodeURIComponent(serverId)}/agent/${encodeURIComponent(agent.id)}`,
    });
  }
  const { projects } = await client.listProjects();
  assert.equal(projects.find(({ projectId }) => projectId === project.projectId)?.projectDisplayName,
    projectName);
  writeFileSync(output, JSON.stringify({ serverId, routes, sdkClientIds: Object.values(sdkClientIds) }),
    { flag: "wx", mode: 0o600 });
} finally {
  await client.close();
}
