// What a composer's attached file is at each moment, and whether the
// files can go with a prompt (the tray, `tray.ts`, moves them along).

import type { AttachmentKind, AttachmentRef } from "../wire/proto";
import { attachmentName, kindOf, looksLike, mimeOf } from "./attach";
import type { Again, Begun } from "./upload";

/** Remove only the files captured for this send. An image's committed
 * node reference owns its preview before the draft releases its bytes. */
export function afterSend(
  items: readonly TrayItem[],
  keep: (ref: AttachmentRef, image: Blob) => void,
  carried?: readonly string[],
): readonly TrayItem[] {
  return items.filter((item) => {
    if (carried !== undefined && !carried.includes(item.key)) return true;
    if (item.state.kind === "ready" && item.kind === "image") {
      keep(item.state.ref, item.file);
    }
    return false;
  });
}

export function fileKeysFor(
  items: readonly TrayItem[],
  refs: readonly AttachmentRef[],
): readonly string[] {
  const sent = new Set(refs.map((ref) => ref.id));
  return items
    .filter(
      (item) => item.state.kind === "ready" && sent.has(item.state.ref.id),
    )
    .map((item) => item.key);
}

export type ItemState =
  /** Not checked yet: no session, or the agent has not said what it
   * takes. */
  | { kind: "held" }
  | { kind: "refused"; reason: string }
  /** Checked, waiting for Send. */
  | { kind: "attached" }
  | { kind: "waiting"; resume: Begun | null }
  | { kind: "uploading"; received: number }
  | { kind: "ready"; ref: AttachmentRef }
  | { kind: "failed"; reason: string; again: Again; resume: Begun | null };

export interface DraftFile {
  /** The page's own key for the chip. */
  key: string;
  name: string;
  mime: string;
  file: Blob;
}

let counter = 0;

export function draftFile(file: Blob, name: string, mime: string): DraftFile {
  counter += 1;
  return { key: `f${String(counter)}`, file, name, mime };
}

export function pickedFile(file: File): DraftFile {
  const mime = mimeOf(file.type);
  return draftFile(file, attachmentName(file.name, kindOf(mime)), mime);
}

export interface TrayItem extends DraftFile {
  kind: AttachmentKind;
  size: number;
  /** An image's thumbnail (a `data:` address) once it is drawn. */
  preview: string | null;
  state: ItemState;
}

/** Whether a tray's files can go with a prompt now. */
export type TrayReady =
  | { kind: "ready"; refs: AttachmentRef[] }
  | { kind: "uploading" }
  | { kind: "blocked"; reason: string };

/** Whether `items` can go with a prompt now. */
export function trayReady(items: readonly TrayItem[]): TrayReady {
  const refs: AttachmentRef[] = [];
  let uploading = false;
  for (const item of items) {
    switch (item.state.kind) {
      case "ready":
        refs.push(item.state.ref);
        break;
      case "refused":
      case "failed":
        return {
          kind: "blocked",
          reason: `${item.name}: ${item.state.reason}`,
        };
      case "held":
      case "attached":
      case "waiting":
      case "uploading":
        uploading = true;
        break;
    }
  }
  return uploading ? { kind: "uploading" } : { kind: "ready", refs };
}

/** Why an image's first bytes are not its type's, or `null` when they
 * are (the node refuses one that is not, and drops its upload). */
export async function checked(item: TrayItem): Promise<string | null> {
  if (item.kind !== "image") {
    return null;
  }
  const head = new Uint8Array(await item.file.slice(0, 16).arrayBuffer());
  const type = item.mime.replace("image/", "").toUpperCase();
  return looksLike(item.mime, head) ? null : `Not a ${type} image`;
}

/** Do not keep Send pending while the authenticated upload target is gone. */
export function returnWaiting(item: TrayItem): TrayItem {
  if (item.state.kind !== "waiting") return item;
  if (item.state.resume === null)
    return { ...item, state: { kind: "attached" } };
  return {
    ...item,
    state: {
      kind: "failed",
      again: "yes",
      resume: item.state.resume,
      reason: "Reconnect to the original machine to retry this upload.",
    },
  };
}
