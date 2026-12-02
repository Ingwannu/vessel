import {
  type ComposerDraftKey,
  type Input,
  type Lifecycle,
  moveDraft,
  readDraft,
  type SavedPill,
  type Snapshot,
  writeDraft,
} from "../bridge/composer-drafts";
import { DraftFiles, sameFiles } from "./composer-draft-files";
import {
  type DraftReceipt,
  type DraftView,
  EMPTY,
} from "./composer-draft-view";
import { fits, wellFormed } from "./drafts";
import type { Fleet } from "./fleet";
import { Store } from "./store";
import type { DraftFile } from "./tray-item";

const INTERVAL = 200;

export const unopenedDraft = new Store(EMPTY);
export type { ComposerDraftKey } from "../bridge/composer-drafts";

/** The write lane belongs to the admitted key, not its mounted React editor.
 * Navigation can unmount a consumer while its write or receipt is in flight. */
export class ComposerDraft {
  readonly view = new Store(EMPTY);
  readonly #files = new DraftFiles();
  readonly #fleet: Fleet;
  readonly #key: ComposerDraftKey;
  #snapshot: Snapshot | null = null;
  #load: Promise<void> | null = null;
  #writing: Promise<boolean> | null = null;
  #pending: Lifecycle | null = null;
  #timer: ReturnType<typeof setTimeout> | null = null;
  #settling = false;
  #textRevision = 0;

  constructor(fleet: Fleet, key: ComposerDraftKey) {
    this.#fleet = fleet;
    this.#key = key;
  }

  open(): Promise<void> {
    if (this.#snapshot !== null) return Promise.resolve();
    this.#load ??= this.#restore().finally(() => {
      this.#load = null;
    });
    return this.#load;
  }

  async #restore(): Promise<void> {
    const bridge = this.#fleet.bridge;
    try {
      const snapshot = await readDraft(bridge, this.#key);
      const input = snapshot.entry?.input;
      const files = await this.#files.restore(
        this.#fleet,
        this.#key,
        input?.files ?? [],
      );
      if (this.#snapshot !== null) return;
      this.#snapshot = snapshot;
      if (this.#pending === null) {
        this.view.set({
          ready: true,
          saving: false,
          text: input?.text ?? "",
          files,
          context: input?.context ?? [],
          problem: null,
        });
      } else {
        this.view.update((held) => ({ ...held, ready: true, problem: null }));
      }
    } catch (error) {
      this.#problem(error);
    }
  }

  type(text: string): void {
    const previous = this.view.get();
    if (previous.text !== text) {
      this.#textRevision += 1;
      this.#edit({ ...previous, text });
    }
  }

  textRevision(): number {
    return this.#textRevision;
  }

  attachments(
    files: readonly DraftFile[],
    context: readonly SavedPill[],
  ): void {
    const previous = this.view.get();
    if (sameFiles(previous.files, files) && previous.context === context)
      return;
    this.#edit({ ...previous, files, context });
  }

  #edit(next: DraftView): void {
    this.view.set({ ...next, saving: true });
    this.#pending = "active";
    this.#timer ??= setTimeout(() => {
      this.#timer = null;
      void this.flush();
    }, INTERVAL);
  }

  /** Mark a delivered snapshot without erasing a later edit in this editor. */
  sent(text: string, revision: number, receipt?: DraftReceipt): void {
    const held = this.view.get();
    const clear = held.text === text && revision === this.#textRevision;
    const files = held.files.filter(
      (file) => receipt?.files.includes(file.key) !== true,
    );
    const context = held.context.filter(
      (pill) => receipt?.context.includes(pill) !== true,
    );
    if (
      !clear &&
      files.length === held.files.length &&
      context.length === held.context.length
    )
      return;
    const next = {
      ...held,
      text: clear ? "" : held.text,
      files,
      context,
      saving: true,
    };
    this.view.set(next);
    this.#pending =
      next.files.length > 0 || next.context.length > 0 ? "active" : "sent";
    void this.flush();
  }

  // Another settlement or selection change can occur while a write drains.
  #canSettle(stillSelected?: () => boolean): boolean {
    return !this.#settling && (stillSelected === undefined || stillSelected());
  }

  /** Wait for the captured revision before the layout disposes the editor. */
  async abandon(): Promise<boolean> {
    if (this.#settling) return false;
    await this.open();
    if (this.#snapshot === null) return false;
    if (this.#writing !== null && !(await this.#writing)) return false;
    if (!this.#canSettle()) return false;
    const before = this.#snapshot;
    const held = this.view.get();
    const revision = this.#textRevision;
    this.#settling = true;
    await this.#write(before, "abandoned", null);
    this.#settling = false;
    if (this.#snapshot === before) return false;
    if (
      this.#textRevision !== revision ||
      this.view.get().context !== held.context ||
      !sameFiles(this.view.get().files, held.files)
    ) {
      void this.flush();
      return false;
    }
    this.#pending = null;
    this.view.set({ ...EMPTY, ready: true });
    return true;
  }

  /** Only an explicit successful create may move the captured source. The
   * new composer owns it before a first message can use those bytes. */
  async transfer(
    to: ComposerDraftKey,
    stillSelected: () => boolean,
  ): Promise<boolean> {
    if (this.#settling) return false;
    await this.open();
    if (!stillSelected() || !(await this.flush())) return false;
    if (!this.#canSettle(stillSelected)) return false;
    const before = this.#snapshot;
    if (before === null) return false;
    if (before.entry?.input == null) return true;
    const next = composerDraft(this.#fleet, to);
    if (next.#pending !== null) return false;
    const held = this.view.get();
    this.#settling = true;
    try {
      const result = await moveDraft(this.#fleet.bridge, this.#key, before, to);
      this.#snapshot = result.source;
      next.#snapshot = result.destination;
      next.view.set({ ...held, problem: null, ready: true });
      next.#files.adopt(
        held.files,
        result.destination.entry?.input?.files ?? [],
      );
      if (this.#pending === null) this.view.set({ ...EMPTY, ready: true });
      return true;
    } catch (error) {
      this.#problem(error);
      return false;
    } finally {
      this.#settling = false;
      void this.flush();
    }
  }

  flush(): Promise<boolean> {
    if (this.#timer !== null) {
      clearTimeout(this.#timer);
      this.#timer = null;
    }
    if (this.#settling) return Promise.resolve(false);
    this.#writing ??= this.#persist().finally(() => {
      this.#writing = null;
    });
    return this.#writing;
  }

  async #persist(): Promise<boolean> {
    if (this.#pending === null) return true;
    await this.open();
    while (this.#pending !== null && this.#snapshot !== null) {
      const lifecycle = this.#pending;
      const held = this.view.get();
      this.#pending = null;
      const before = this.#snapshot;
      try {
        const input = lifecycle === "active" ? await this.#input(held) : null;
        await this.#write(before, lifecycle, input);
        if (this.#snapshot === before)
          throw new Error("The draft was not kept.");
      } catch (error) {
        this.#pending ??= lifecycle;
        if (this.view.get().problem === null) this.#problem(error);
        return false;
      }
    }
    if (this.#pending !== null) return false;
    if (this.view.get().saving)
      this.view.update((held) => ({ ...held, saving: false }));
    return true;
  }

  async #input(held: DraftView): Promise<Input> {
    if (!fits(held.text)) throw new Error("This draft is too long to keep.");
    const files = await this.#files.stage(this.#fleet, held.files);
    return { text: wellFormed(held.text), files, context: held.context };
  }

  async #write(
    before: Snapshot,
    lifecycle: Lifecycle,
    input: Input | null,
  ): Promise<void> {
    try {
      this.#snapshot = await writeDraft(
        this.#fleet.bridge,
        this.#key,
        before,
        lifecycle,
        input,
      );
      if (this.view.get().problem !== null) {
        this.view.update((held) => ({ ...held, problem: null }));
      }
    } catch (error) {
      this.#problem(error);
    }
  }

  #problem(error: unknown): void {
    const problem =
      error instanceof Error ? error.message : "The draft could not be kept.";
    this.view.update((held) => ({ ...held, problem, saving: false }));
  }
}

const fleets = new WeakMap<Fleet, Map<string, ComposerDraft>>();

export function composerDraft(
  fleet: Fleet,
  key: ComposerDraftKey,
): ComposerDraft {
  const all = fleets.get(fleet) ?? new Map<string, ComposerDraft>();
  fleets.set(fleet, all);
  const id = JSON.stringify(key);
  const found = all.get(id);
  if (found !== undefined) return found;
  const draft = new ComposerDraft(fleet, key);
  all.set(id, draft);
  return draft;
}
