import {
  type ComposerDraftKey,
  type Input,
  readDraftFile,
  stageDraftFile,
} from "../bridge/composer-drafts";
import type { Fleet } from "./fleet";
import { type DraftFile, draftFile } from "./tray-item";

type SavedFile = Input["files"][number];

export function sameFiles(
  old: readonly DraftFile[],
  current: readonly DraftFile[],
): boolean {
  return (
    old.length === current.length &&
    old.every((file, index) => file.key === current[index]?.key)
  );
}

/** Bind immutable bridge byte handles to the actual files displayed in a
 * tray. Navigation and a retry can then checkpoint metadata without a
 * second upload or a new attachment identity. */
export class DraftFiles {
  readonly #saved = new Map<string, SavedFile>();

  async restore(
    fleet: Fleet,
    key: ComposerDraftKey,
    saved: readonly SavedFile[],
  ): Promise<DraftFile[]> {
    const files = [];
    for (const descriptor of saved) {
      const bytes = await readDraftFile(fleet.bridge, key, descriptor);
      const file = draftFile(bytes, descriptor.name, descriptor.mime);
      this.#saved.set(file.key, descriptor);
      files.push(file);
    }
    return files;
  }

  async stage(fleet: Fleet, files: readonly DraftFile[]): Promise<SavedFile[]> {
    const keys = new Set(files.map((file) => file.key));
    for (const key of this.#saved.keys()) {
      if (!keys.has(key)) this.#saved.delete(key);
    }
    const descriptors = [];
    for (const file of files) {
      let saved = this.#saved.get(file.key);
      if (saved === undefined) {
        saved = await stageDraftFile(
          fleet.bridge,
          file.file,
          file.name,
          file.mime,
        );
        this.#saved.set(file.key, saved);
      }
      descriptors.push(saved);
    }
    return descriptors;
  }

  adopt(files: readonly DraftFile[], descriptors: readonly SavedFile[]): void {
    descriptors.forEach((descriptor, index) => {
      const file = files[index];
      if (file !== undefined) this.#saved.set(file.key, descriptor);
    });
  }
}
