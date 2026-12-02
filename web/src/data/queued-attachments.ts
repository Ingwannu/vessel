import type { NodeKey } from "../wire/bridge";
import type { ContentBlock, SessionId } from "../wire/proto";
import { Store } from "./store";

/** The original session holding a recovered image's bytes. */
export interface QueuedAttachmentSource {
  readonly node: NodeKey;
  readonly session: SessionId;
}

/** Keep source identity alongside the recovered blocks without altering resubmission. */
export class QueuedAttachments {
  readonly blocks = new Store<readonly ContentBlock[]>([]);
  // A removed block's provenance must not keep it alive or follow another row.
  readonly #imageSources = new WeakMap<ContentBlock, QueuedAttachmentSource>();

  recover(
    content: readonly ContentBlock[],
    source: QueuedAttachmentSource,
  ): void {
    const carried = content.filter((block) => block.type !== "text");
    for (const block of carried) {
      if (block.type === "attachment" && block.attachment.kind === "image") {
        this.#imageSources.set(block, source);
      }
    }
    this.blocks.update((blocks) => [...blocks, ...carried]);
  }

  imageSource(block: ContentBlock): QueuedAttachmentSource | undefined {
    return this.#imageSources.get(block);
  }
}
