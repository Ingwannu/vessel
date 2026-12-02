// The files attached to one composer, and their uploads (milestone 11,
// Track A-page): picked, pasted or dropped, checked against what the
// agent takes and the node's limits as they come, sent when the prompt
// is, each with its progress, failure, retry and removal.
//
// Files upload when the composer sends, preserving node capacity when
// a draft attachment is removed. ADRs 0025 and 0028 cover node ownership
// and the separate, durable copy of ordinary composer attachments.

import type {
  AgentAbilities,
  AttachmentLimits,
  AttachmentRef,
} from "../wire/proto";
import { kindOf, mimeOf, refusal, refusalLine } from "./attach";
import { QueuedAttachments } from "./queued-attachments";
import { Store } from "./store";
import { thumbnail } from "./thumbnail";
import {
  afterSend,
  checked,
  type DraftFile,
  pickedFile,
  type ItemState,
  type TrayItem,
  type TrayReady,
  returnWaiting,
  trayReady,
} from "./tray-item";
import { type Begun, send, type UploadCalls } from "./upload";

/** Where a tray's files go, once there is a session. */
export interface TrayTarget {
  calls: UploadCalls;
  abilities: AgentAbilities | null;
  limits: AttachmentLimits;
  /** The agent's name, for a refusal's words. */
  agent: string;
}

/** Files uploading at once from one composer (the node allows a caller
 * four; two leaves room for another tab). */
const AT_ONCE = 2;

/** A chip's thumbnail is 24px; drawn at twice that. */
const CHIP_THUMB = 48;

export class Tray {
  readonly items = new Store<readonly TrayItem[]>([]);
  readonly queuedAttachments = new QueuedAttachments();
  readonly queuedBlocks = this.queuedAttachments.blocks;
  takingQueued = false;
  #target: TrayTarget | null = null;
  /** Keys whose upload was asked to stop. */
  readonly #stopping = new Set<string>();

  /** Attach `files`, each checked as it comes. */
  add(files: readonly File[]): void {
    this.restore(files.map(pickedFile));
  }

  /** A restored file keeps its checkpoint identity in this tray. */
  restore(files: readonly DraftFile[]): void {
    const keys = new Set(this.items.get().map((item) => item.key));
    const added = files
      .filter((file) => !keys.has(file.key))
      .map((source): TrayItem => ({
        ...source,
        kind: kindOf(mimeOf(source.mime)),
        size: source.file.size,
        preview: null,
        state: { kind: "held" },
      }));
    if (added.length === 0) return;
    this.items.update((items) => [...items, ...added]);
    for (const item of added) {
      if (item.kind === "image") {
        void thumbnail(item.file, CHIP_THUMB).then((preview) => {
          this.items.update((items) =>
            items.map((candidate) =>
              candidate.key === item.key
                ? { ...candidate, preview }
                : candidate,
            ),
          );
        });
      }
    }
    this.#settle();
  }

  /** Where the files go from now; `null` while there is nowhere. */
  target(target: TrayTarget | null): void {
    this.#target = target;
    if (target === null) {
      this.items.update((items) => items.map(returnWaiting));
    } else {
      // The agent may take now what it did not (it said what it takes
      // since): look at refused files again.
      this.items.update((items) =>
        items.map((item) =>
          item.state.kind === "refused"
            ? { ...item, state: { kind: "held" } }
            : item,
        ),
      );
    }
    this.#settle();
  }

  /** Take a file out, stopping its upload. */
  remove(key: string): void {
    const item = this.items.get().find((candidate) => candidate.key === key);
    if (item === undefined) {
      return;
    }
    this.#stopping.add(key);
    this.items.update((items) =>
      items.filter((candidate) => candidate.key !== key),
    );
    this.#settle();
  }

  /** Upload a failed file again, from what the node has. */
  retry(key: string): void {
    this.items.update((items) =>
      items.map((item) =>
        item.key === key &&
        item.state.kind === "failed" &&
        item.state.again === "yes"
          ? { ...item, state: { kind: "waiting", resume: item.state.resume } }
          : item,
      ),
    );
    this.#settle();
  }

  /** Upload what is attached, then answer whether the prompt can go. */
  async upload(): Promise<TrayReady> {
    this.items.update((items) =>
      items.map((item) =>
        item.state.kind === "attached"
          ? { ...item, state: { kind: "waiting", resume: null } }
          : item,
      ),
    );
    this.#settle();
    const busy = () =>
      this.items
        .get()
        .some(
          (item) =>
            item.state.kind === "waiting" || item.state.kind === "uploading",
        );
    while (busy()) {
      await new Promise<void>((resolve) => {
        const stop = this.items.subscribe(() => {
          stop();
          resolve();
        });
      });
    }
    return this.ready();
  }

  /** Whether the files can go with a prompt. */
  ready(): TrayReady {
    return trayReady(this.items.get());
  }

  /** Empty the tray once its files went with a prompt; its images are
   * handed to `keep` (the timeline shows them from here, not from the
   * machine). */
  sent(
    keep: (ref: AttachmentRef, image: Blob) => void,
    carried?: readonly string[],
  ): void {
    this.items.update((items) => afterSend(items, keep, carried));
  }

  /** Drop every file (the tray is forgotten). */
  dispose(): void {
    this.queuedBlocks.set([]);
    for (const item of this.items.get()) {
      this.#stopping.add(item.key);
    }
    this.items.set([]);
  }

  #set(key: string, state: ItemState): void {
    this.items.update((items) =>
      items.map((item) => (item.key === key ? { ...item, state } : item)),
    );
  }

  /** Check what is held, and start what waits, two at a time. */
  #settle(): void {
    const target = this.#target;
    if (target === null) {
      return;
    }
    const kept: TrayItem[] = [];
    const next = this.items.get().map((item): TrayItem => {
      if (item.state.kind !== "held") {
        if (item.state.kind !== "refused") {
          kept.push(item);
        }
        return item;
      }
      const refused = refusal(item, kept, target.abilities, target.limits);
      if (refused !== null) {
        const reason = refusalLine(refused, target.agent);
        return { ...item, state: { kind: "refused", reason } };
      }
      kept.push(item);
      return { ...item, state: { kind: "attached" } };
    });
    this.items.set(next);
    let running = next.filter((item) => item.state.kind === "uploading").length;
    for (const item of next) {
      if (running >= AT_ONCE) {
        break;
      }
      if (item.state.kind === "waiting") {
        running += 1;
        this.#upload(item, item.state.resume, target.calls);
      }
    }
  }

  #upload(item: TrayItem, resume: Begun | null, calls: UploadCalls): void {
    this.#stopping.delete(item.key);
    this.#set(item.key, { kind: "uploading", received: resume?.received ?? 0 });
    const stopped = () => this.#stopping.has(item.key);
    void checked(item).then(async (problem) => {
      if (problem !== null) {
        this.#set(item.key, {
          kind: "failed",
          reason: problem,
          again: "never",
          resume: null,
        });
        this.#settle();
        return;
      }
      const end = await send(
        calls,
        item.file,
        item.name,
        item.mime,
        resume,
        (received) => {
          if (!stopped()) {
            this.#set(item.key, { kind: "uploading", received });
          }
        },
        stopped,
      );
      this.#stopping.delete(item.key);
      switch (end.kind) {
        case "done":
          this.#set(item.key, { kind: "ready", ref: end.ref });
          break;
        case "failed":
          this.#set(item.key, {
            kind: "failed",
            reason: end.problem.message,
            again: end.again,
            resume: end.resume,
          });
          break;
        case "stopped":
          break;
      }
      this.#settle();
    });
  }
}
