// Hold exact replies from the disposable project's real framed node so
// the browser can exercise search and clone progress before release.

import type { Page } from "@playwright/test";

import { parse } from "../src/bridge/frames";

function has<K extends string>(
  value: unknown,
  key: K,
): value is Record<K, unknown> {
  return typeof value === "object" && value !== null && key in value;
}

export function member(value: unknown, key: string): unknown {
  return has(value, key) ? value[key] : undefined;
}

type Delayed = "folder" | "repository" | "watch";

interface ProjectReplies {
  calls: { add: number; clone: number };
  release: Map<Delayed, () => void>;
}

export async function delayProjectReplies(
  page: Page,
  folder: string,
  cloneUrl: string,
): Promise<ProjectReplies> {
  const pending = new Map<number, Delayed>();
  const release = new Map<Delayed, () => void>();
  const finished = new Set<Delayed>();
  const calls = { add: 0, clone: 0 };
  await page.routeWebSocket(/\/api\/ws$/u, (socket) => {
    const server = socket.connectToServer();
    socket.onMessage((packet) => {
      const frame: unknown = JSON.parse(packet.toString());
      const call = member(frame, "call");
      const method = member(call, "method");
      const id = member(frame, "id");
      if (member(frame, "type") === "call" && typeof id === "number") {
        if (method === "project.add") calls.add += 1;
        if (method === "project.clone") calls.clone += 1;
        if (
          method === "folder.suggest" &&
          member(member(call, "params"), "query") === folder
        ) {
          pending.set(id, "folder");
        }
        if (
          method === "forge.repos" &&
          member(member(call, "params"), "query") === cloneUrl
        ) {
          pending.set(id, "repository");
        }
        if (method === "project.get" && calls.clone > 0) {
          pending.set(id, "watch");
        }
      }
      server.send(packet);
    });
    server.onMessage((packet) => {
      const frame = parse(packet.toString());
      const kind = frame.type === "reply" ? pending.get(frame.id) : undefined;
      if (kind !== undefined && !finished.has(kind)) {
        release.set(kind, () => {
          finished.add(kind);
          socket.send(packet);
        });
        return;
      }
      socket.send(packet);
    });
  });
  return { calls, release };
}
