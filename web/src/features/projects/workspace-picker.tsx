import { useNavigate } from "@tanstack/react-router";
import { useEffect, useRef, useState } from "react";

import { useFleet, useFleetState } from "../../context";
import {
  type WorkspaceHost,
  openWorkspaceDirectory,
  supportsWorkspaceOpening,
} from "../../data/workspace/directory-entry";
import { loadProjects } from "../../data/workspace/project-store";
import { Banner, Button, Dialog, Skeleton, TextField } from "../../ui/kit";
import type { WorkspaceId } from "../../wire/proto";
import { useWorkspaceRegistry } from "./use-workspace-registry";

export function WorkspacePicker({
  host,
  close,
}: {
  host: WorkspaceHost;
  close: () => void;
}) {
  const fleet = useFleet();
  const navigate = useNavigate();
  const registry = useWorkspaceRegistry(host);
  const status = useFleetState((state) => state.statuses[host.node]);
  const [path, setPath] = useState("");
  const [failure, setFailure] = useState<string | null>(null);
  const [pending, setPending] = useState(false);
  const waiting = useRef(false);
  useEffect(
    () => () => {
      waiting.current = false;
    },
    [],
  );
  const canOpen =
    status?.state === "connected" &&
    status.node.id === host.owner &&
    supportsWorkspaceOpening(status.protocol);
  const go = (workspace: WorkspaceId): void => {
    close();
    void navigate({
      to: "/workspaces/$node/$owner/$workspace",
      params: { ...host, workspace },
    });
  };
  const submit = (): void => {
    if (!canOpen || waiting.current || path.trim() === "") return;
    waiting.current = true;
    setPending(true);
    setFailure(null);
    void openWorkspaceDirectory(fleet, host, path.trim()).then((result) => {
      if (!waiting.current) return;
      waiting.current = false;
      setPending(false);
      if (result.ok) {
        void loadProjects(fleet, host.node);
        go(result.value.id);
      } else setFailure(result.problem.message);
    });
  };
  const dismiss = (): void => {
    waiting.current = false;
    close();
  };
  const result = registry.result;
  const workspaces =
    result?.ok === true
      ? result.value.workspaces.filter(
          (item) => item.visibility === "foreground",
        )
      : [];
  return (
    <Dialog title="Workspaces" onClose={dismiss}>
      {canOpen ? (
        <>
          <TextField
            aria-label="Workspace directory"
            placeholder="Directory on this machine"
            value={path}
            onChange={setPath}
            disabled={pending}
            onKeyDown={(event) => {
              if (event.key === "Enter") {
                event.preventDefault();
                submit();
              }
            }}
          />
          <Button
            busy={pending}
            disabled={pending || path.trim() === ""}
            onClick={submit}
          >
            Open workspace by directory
          </Button>
        </>
      ) : (
        <p>Opening by directory requires a newer machine.</p>
      )}
      {failure === null ? null : <Banner tone="error">{failure}</Banner>}
      {result === null ? (
        <Skeleton />
      ) : result.ok ? (
        workspaces.length === 0 ? (
          <p>No workspaces on this machine.</p>
        ) : (
          <ul aria-label="Workspaces on this machine">
            {workspaces.map((workspace) => (
              <li key={workspace.id}>
                <Button
                  disabled={pending}
                  onClick={() => {
                    go(workspace.id);
                  }}
                >
                  {workspace.title ?? workspace.path}
                </Button>
                {workspace.lifecycle.kind === "archived" ? " Archived" : null}
              </li>
            ))}
          </ul>
        )
      ) : (
        <Banner tone="error">{result.problem.message}</Banner>
      )}
    </Dialog>
  );
}
