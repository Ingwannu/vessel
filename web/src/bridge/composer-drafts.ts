import type { NodeId, SessionId, WorkspaceRoot } from "../wire/proto";
import type { Keyed } from "./preview";

export type DraftPlace =
  WorkspaceRoot | { kind: "session"; session: SessionId };
export type ComposerDraftKey =
  | { kind: "new" }
  | { kind: "session"; node: NodeId; session: SessionId }
  | { kind: "workspace"; node: NodeId; place: DraftPlace };
export type Lifecycle = "active" | "sent" | "abandoned";

interface SavedFile {
  id: string;
  name: string;
  mime: string;
  size: number;
}

export interface SavedPill {
  kind: "comment" | "review" | "check" | "file";
  id: string;
  title: string;
  detail: string | null;
  text: string;
}

export interface Input {
  text: string;
  files: readonly SavedFile[];
  context: readonly SavedPill[];
}

export interface Snapshot {
  revision: number;
  entry: { id: string; input: Input | null } | null;
}

function record(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function id(value: unknown): value is string {
  return typeof value === "string" && /^[0-9a-f]{32}$/.test(value);
}

function integer(value: unknown): value is number {
  return typeof value === "number" && Number.isSafeInteger(value) && value >= 0;
}

function file(value: unknown): value is SavedFile {
  return (
    record(value) &&
    id(value["id"]) &&
    typeof value["name"] === "string" &&
    typeof value["mime"] === "string" &&
    integer(value["size"])
  );
}

function pill(value: unknown): value is SavedPill {
  if (!record(value)) return false;
  const kind = value["kind"];
  return (
    (kind === "comment" ||
      kind === "review" ||
      kind === "check" ||
      kind === "file") &&
    typeof value["id"] === "string" &&
    typeof value["title"] === "string" &&
    (value["detail"] === null || typeof value["detail"] === "string") &&
    typeof value["text"] === "string"
  );
}

function input(value: unknown): value is Input {
  return (
    record(value) &&
    typeof value["text"] === "string" &&
    Array.isArray(value["files"]) &&
    value["files"].every(file) &&
    Array.isArray(value["context"]) &&
    value["context"].every(pill)
  );
}

function snapshot(value: unknown): value is Snapshot {
  if (!record(value) || !integer(value["revision"])) return false;
  const entry = value["entry"];
  return (
    entry === null ||
    (record(entry) &&
      id(entry["id"]) &&
      (entry["input"] === null || input(entry["input"])))
  );
}

export async function readDraft(
  bridge: Keyed,
  key: ComposerDraftKey,
): Promise<Snapshot> {
  const response = await json(bridge, { op: "read", key });
  return readSnapshot(response);
}

export async function writeDraft(
  bridge: Keyed,
  key: ComposerDraftKey,
  before: Snapshot,
  lifecycle: Lifecycle,
  input: Input | null,
): Promise<Snapshot> {
  const response = await json(bridge, {
    op: "write",
    key,
    lifecycle,
    input,
    base: {
      revision: before.revision,
      present: before.entry !== null,
      id: before.entry?.id ?? null,
    },
  });
  return readSnapshot(response);
}

export async function moveDraft(
  bridge: Keyed,
  key: ComposerDraftKey,
  before: Snapshot,
  to: ComposerDraftKey,
): Promise<{ source: Snapshot; destination: Snapshot }> {
  const response = await json(bridge, {
    op: "move",
    key,
    to,
    base: {
      revision: before.revision,
      present: before.entry !== null,
      id: before.entry?.id ?? null,
    },
  });
  const value: unknown = await response.json();
  if (
    !record(value) ||
    !snapshot(value["source"]) ||
    !snapshot(value["destination"])
  ) {
    throw new Error("The bridge did not confirm draft transfer.");
  }
  return { source: value["source"], destination: value["destination"] };
}

export async function readDraftFile(
  bridge: Keyed,
  key: ComposerDraftKey,
  file: SavedFile,
): Promise<Blob> {
  const response = await json(bridge, { op: "file", key, id: file.id });
  const bytes = await response.blob();
  if (bytes.size !== file.size)
    throw new Error("A saved draft attachment has changed.");
  return bytes.slice(0, bytes.size, file.mime);
}

export async function stageDraftFile(
  bridge: Keyed,
  file: Blob,
  name: string,
  mime: string,
): Promise<SavedFile> {
  const response = await send(
    bridge,
    "/stage",
    file,
    "application/octet-stream",
    false,
  );
  const value: unknown = await response.json();
  if (!id(value)) throw new Error("The bridge kept no draft attachment.");
  return { id: value, name, mime, size: file.size };
}

async function readSnapshot(response: Response): Promise<Snapshot> {
  const value: unknown = await response.json();
  if (!snapshot(value)) throw new Error("The saved draft could not be read.");
  return value;
}

function json(bridge: Keyed, value: unknown): Promise<Response> {
  const body = JSON.stringify(value);
  return send(
    bridge,
    "",
    body,
    "application/json",
    new Blob([body]).size < 48 * 1024,
  );
}

async function send(
  bridge: Keyed,
  suffix: string,
  body: BodyInit,
  type: string,
  keepalive: boolean,
): Promise<Response> {
  const key = bridge.sessionKey;
  if (key === null)
    throw new Error("The draft has not reached the local UI bridge.");
  const response = await fetch(`/api/composer-drafts${suffix}`, {
    method: "POST",
    headers: { Authorization: `Bearer ${key}`, "Content-Type": type },
    body,
    keepalive,
    cache: "no-store",
    credentials: "same-origin",
    referrerPolicy: "no-referrer",
  });
  if (!response.ok) {
    const message = await response.text();
    const problem =
      message === ""
        ? "The local UI bridge could not keep the draft."
        : message;
    throw new Error(problem);
  }
  return response;
}
