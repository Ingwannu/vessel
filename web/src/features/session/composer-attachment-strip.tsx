import type { ContextTray } from "../../data/context-tray";
import type { QueuedAttachmentSource } from "../../data/queued-attachments";
import type { Tray } from "../../data/tray";
import { AttachmentStrip } from "../compose/attachment-strip";
import { EditingStrip } from "./editing-strip";

/** Inline queue editing hides the ordinary draft's attachments until it ends. */
export function ComposerAttachmentStrip({
  tray,
  context,
  source,
  cancelEdit,
}: {
  tray: Tray;
  context: ContextTray;
  source: QueuedAttachmentSource;
  cancelEdit: (() => void) | null;
}) {
  return cancelEdit === null ? (
    <AttachmentStrip tray={tray} context={context} source={source} />
  ) : (
    <EditingStrip onCancel={cancelEdit} />
  );
}
