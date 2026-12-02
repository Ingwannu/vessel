import { Link } from "@tanstack/react-router";
import { useRef, useState } from "react";

import { useFleet, useFleetState } from "../../context";
import {
  type WorkspaceHost,
  restoreInspectedWorkspace,
  supportsWorkspaceRestore,
} from "../../data/workspace/directory-entry";
import { useProjects } from "../../data/workspace/project-store";
import { Banner, Button, Skeleton } from "../../ui/kit";
import type { WorkspaceId } from "../../wire/proto";
import { useWorkspaceRegistry } from "./use-workspace-registry";

export function DirectoryWorkspace({
  node,
  owner,
  workspace,
}: WorkspaceHost & { workspace: WorkspaceId }) {
  const fleet = useFleet();
  const status = useFleetState((state) => state.statuses[node]);
  const { result, refresh } = useWorkspaceRegistry({ node, owner });
  const projects = useProjects(
    fleet,
    status?.state === "connected" && status.node.id === owner ? node : null,
  );
  const inFlight = useRef(false);
  const [pending, setPending] = useState(false);
  const [error, setError] = useState<string | null>(null);
  // A failed CAS needs an explicit read before this page offers another write.
  const [reinspect, setReinspect] = useState(false);
  const snapshot = result?.ok === true ? result.value : null;
  const entry = snapshot?.workspaces.find((row) => row.id === workspace);
  const project =
    projects.kind === "ready"
      ? projects.list.projects.find((row) => row.id === entry?.project)
      : undefined;
  const sessions =
    snapshot?.memberships.flatMap((member) =>
      member.workspace === workspace && member.resource.kind === "session"
        ? [member.resource.session]
        : [],
    ) ?? [];
  const canRestore =
    status?.state === "connected" &&
    status.node.id === owner &&
    supportsWorkspaceRestore(status.protocol);
  const restore = (): void => {
    if (
      !canRestore ||
      reinspect ||
      inFlight.current ||
      entry?.lifecycle.kind !== "archived"
    )
      return;
    inFlight.current = true;
    setPending(true);
    setError(null);
    void restoreInspectedWorkspace(fleet, { node, owner }, entry)
      .then(async (settled) => {
        if (settled.ok) await refresh();
        else {
          setError(settled.problem.message);
          setReinspect(true);
        }
      })
      .finally(() => {
        inFlight.current = false;
        setPending(false);
      });
  };
  const inspectAgain = (): void => {
    if (inFlight.current) return;
    inFlight.current = true;
    setPending(true);
    void refresh().finally(() => {
      inFlight.current = false;
      setReinspect(false);
      setError(null);
      setPending(false);
    });
  };
  return (
    <div className="page">
      <Link
        to="/settings/$section"
        params={{ section: "projects" }}
        search={{ machine: node }}
      >
        Projects
      </Link>
      <h1>
        {entry?.title ??
          project?.directory_identity ??
          entry?.path ??
          "Workspace"}
      </h1>
      {result === null ? (
        <Skeleton />
      ) : !result.ok ? (
        <Banner tone="error">{result.problem.message}</Banner>
      ) : entry === undefined ? (
        <Banner tone="error">
          This workspace is no longer in the original machine’s registry.
        </Banner>
      ) : (
        <>
          <p>{entry.path}</p>
          {entry.lifecycle.kind === "archived" ? (
            <>
              <p>This workspace is archived.</p>
              {canRestore ? (
                <Button
                  busy={pending}
                  disabled={pending || reinspect}
                  onClick={restore}
                >
                  Restore workspace
                </Button>
              ) : (
                <p>Restore requires a newer machine.</p>
              )}
            </>
          ) : entry.lifecycle.kind === "active" ? (
            sessions.length === 0 ? (
              <p>No sessions in this workspace yet.</p>
            ) : (
              <ul aria-label="Workspace sessions">
                {sessions.map((session) => (
                  <li key={session}>
                    <Link
                      to="/sessions/$node/$id"
                      params={{ node, id: session }}
                      onClick={(event) => {
                        if (fleet.store.get().statuses[node] !== status)
                          event.preventDefault();
                      }}
                    >
                      Open session {session}
                    </Link>
                  </li>
                ))}
              </ul>
            )
          ) : (
            <p>Workspace lifecycle operation in progress.</p>
          )}
        </>
      )}
      {error === null ? null : <Banner tone="error">{error}</Banner>}
      <Button disabled={pending} onClick={inspectAgain}>
        Refresh workspace
      </Button>
    </div>
  );
}
