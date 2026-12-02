import "./attachment-image-dialog.css";

import { useEffect, useState } from "react";

import { dataAddress } from "../../data/thumbnail";
import { Dialog } from "../../ui/kit";

type Resolution =
  | { kind: "reading" }
  | { kind: "unreadable" }
  | { kind: "ready"; address: string };

const READING: Resolution = { kind: "reading" };

/** Materialize the full-size data URL only while a preview is open. */
export function AttachmentImageDialog({
  name,
  read,
  onClose,
}: {
  name: string;
  read: () => Promise<Blob | null>;
  onClose: () => void;
}) {
  const [lookup, setLookup] = useState<{
    read: typeof read;
    resolution: Resolution;
  }>({
    read,
    resolution: READING,
  });
  if (lookup.read !== read) setLookup({ read, resolution: READING });
  const resolution = lookup.read === read ? lookup.resolution : READING;
  useEffect(() => {
    let current = true;
    const finish = (address: string | null) => {
      if (current) {
        setLookup({
          read,
          resolution:
            address === null
              ? { kind: "unreadable" }
              : { kind: "ready", address },
        });
      }
    };
    void Promise.resolve()
      .then(read)
      .then((blob) => (blob === null ? null : dataAddress(blob)))
      .then(finish, () => {
        finish(null);
      });
    return () => {
      current = false;
    };
  }, [read]);
  return (
    <Dialog title={name} size="lg" onClose={onClose}>
      {resolution.kind === "reading" ? (
        <span className="image-full-note" role="status">
          Reading the image
        </span>
      ) : resolution.kind === "unreadable" ? (
        <span className="image-full-note" role="alert">
          Could not read the image.
        </span>
      ) : (
        <DecodedImage
          key={resolution.address}
          address={resolution.address}
          name={name}
        />
      )}
    </Dialog>
  );
}

/** Only the mounted image can settle its decode. A sibling's load or
 * error may arrive after the dialog has moved to a different reader. */
function DecodedImage({ address, name }: { address: string; name: string }) {
  const [decode, setDecode] = useState<"pending" | "ready" | "failed">(
    "pending",
  );
  return decode === "failed" ? (
    <span className="image-full-note" role="alert">
      Could not display the image.
    </span>
  ) : (
    <>
      {decode === "pending" ? (
        <span className="image-full-note" role="status">
          Preparing the image
        </span>
      ) : null}
      <img
        className="image-full"
        src={address}
        alt={name}
        hidden={decode === "pending"}
        onLoad={() => {
          setDecode("ready");
        }}
        onError={() => {
          setDecode("failed");
        }}
      />
    </>
  );
}
