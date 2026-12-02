import { type ComponentProps, type ReactNode, useState } from "react";

import { sizeWord } from "../../data/workspace/size";
import { languageOf } from "../../data/workspace/syntax-languages";
import { EmptyState } from "../../ui/kit";
import type { RelPath } from "../../wire/proto";
import { LazyFileEditor } from "./file-editor-entry";
import { FileLines } from "./file-lines";
import { FilePreview, type PreviewProps } from "./file-preview";
import { type FileText, versionKey } from "./use-file";

/** Retain both text surfaces within the editor owner's file opening. */
export function FileTextViews({
  path,
  text,
  active,
  previewing,
  tooLargeToPreview,
  source,
  editor,
  preview,
}: {
  path: RelPath;
  text: Extract<FileText, { kind: "text" }>;
  active: boolean;
  previewing: boolean;
  tooLargeToPreview: boolean;
  source: Pick<
    ComponentProps<typeof FileLines>,
    "node" | "session" | "goTo" | "onMore"
  >;
  editor: Omit<ComponentProps<typeof LazyFileEditor>, "path"> | null;
  preview: Omit<PreviewProps, "path" | "version" | "active"> | null;
}) {
  return (
    <div className="file-text-views">
      <FileSide visible={!previewing}>
        {editor === null ? (
          <FileLines
            {...source}
            path={path}
            lines={text.lines}
            language={languageOf(path)}
            hasMore={text.next !== null}
            active={active && !previewing}
          />
        ) : (
          <LazyFileEditor {...editor} path={path} />
        )}
      </FileSide>
      {preview === null ? null : (
        <FileSide visible={previewing}>
          {tooLargeToPreview ? (
            <EmptyState title="This file is too large to display" icon="file">
              {sizeWord(text.version.size)}
            </EmptyState>
          ) : (
            <FilePreview
              {...preview}
              path={path}
              version={versionKey(text.version)}
              active={active && previewing}
            />
          )}
        </FileSide>
      )}
    </div>
  );
}

/** Each side owns its scroll and input state after the person first opens it. */
function FileSide({
  visible,
  children,
}: {
  visible: boolean;
  children: ReactNode;
}) {
  const [shown, setShown] = useState(visible);
  if (!shown && visible) setShown(true);
  if (!shown && !visible) return null;
  return (
    <div className="file-text-side" inert={!visible}>
      {children}
    </div>
  );
}
