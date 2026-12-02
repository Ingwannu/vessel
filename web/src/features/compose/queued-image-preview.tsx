import { useCallback, useState } from "react";

import { useFleet } from "../../context";
import { readImage } from "../../data/images";
import { IconButton, Tooltip } from "../../ui/kit";
import type { NodeKey } from "../../wire/bridge";
import type { AttachmentRef, SessionId } from "../../wire/proto";
import { AttachmentImageDialog } from "./attachment-image-dialog";

/** An image recovered from the queue still lives on its original session. */
export function QueuedImagePreview({
  node,
  session,
  file,
}: {
  node: NodeKey;
  session: SessionId;
  file: AttachmentRef;
}) {
  const fleet = useFleet();
  const [open, setOpen] = useState(false);
  const { id, mime, name } = file;
  const read = useCallback(
    () => readImage(fleet, node, session, id, mime),
    [fleet, node, session, id, mime],
  );
  const label = `Open ${name}`;
  return (
    <>
      <Tooltip label={label}>
        <IconButton
          label={label}
          icon="zoom-in"
          size="xs"
          onClick={() => {
            setOpen(true);
          }}
        />
      </Tooltip>
      {open ? (
        <AttachmentImageDialog
          name={name}
          read={read}
          onClose={() => {
            setOpen(false);
          }}
        />
      ) : null}
    </>
  );
}
