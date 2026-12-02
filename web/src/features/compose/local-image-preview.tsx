import { useCallback, useState } from "react";

import { Button, Icon } from "../../ui/kit";
import { AttachmentImageDialog } from "./attachment-image-dialog";

/** Use the composer-owned file so opening its thumbnail cannot send,
 * upload, or change the attachment that will be submitted. */
export function LocalImagePreview({
  file,
  name,
  thumb,
}: {
  file: Blob;
  name: string;
  thumb: string | null;
}) {
  const [open, setOpen] = useState(false);
  const read = useCallback(() => Promise.resolve(file), [file]);
  return (
    <>
      <span className="attachment-preview">
        <Button
          variant="ghost"
          size="xs"
          aria-label={`Open ${name}`}
          onClick={() => {
            setOpen(true);
          }}
        >
          {thumb === null ? (
            <span className="attachment-icon">
              <Icon name="file" size={14} />
            </span>
          ) : (
            <img className="attachment-thumb" src={thumb} alt="" />
          )}
        </Button>
      </span>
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
