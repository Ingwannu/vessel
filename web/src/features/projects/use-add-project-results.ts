import { useMemo } from "react";

import type { Fleet } from "../../data/fleet";
import type {
  AddProjectMachine,
  AddProjectPage,
} from "../../data/workspace/add-project/model";
import {
  buildRows,
  type FlowRow,
  searchesDirectories,
} from "../../data/workspace/add-project/rows";
import { visibleActiveIndex } from "../../data/workspace/add-project/tabs";
import { useProjects } from "../../data/workspace/project-store";
import type { NodeStatus } from "../../wire/bridge";
import { PROJECT_DIRECTORY_PROTOCOL } from "../../wire/proto";
import { useMachineFolders } from "./use-machine-folders";
import { useMachineRepositories } from "./use-machine-repositories";

interface AddProjectSearchResults {
  rows: FlowRow[];
  activeIndex: number;
  loading: boolean;
  queryError: string | null;
}

export function useAddProjectResults(
  fleet: Fleet,
  page: AddProjectPage,
  machines: readonly AddProjectMachine[],
  machine: AddProjectMachine | null,
  status: NodeStatus | undefined,
  previousParent: string | null,
): AddProjectSearchResults {
  const node = page.kind === "host" ? null : page.node;
  const projects = useProjects(fleet, node);
  const recentPaths = useMemo(
    () =>
      status?.state === "connected" && projects.kind === "ready"
        ? projects.list.projects.map((project) => project.root)
        : [],
    [projects, status],
  );
  const query = "query" in page ? page.query : "";
  const folders = useMachineFolders(
    fleet,
    node,
    query,
    searchesDirectories(page) && query.trim() !== "",
    status,
  );
  const repositories = useMachineRepositories(
    fleet,
    node,
    query,
    page.kind === "github-search" &&
      machine?.canSearchGithubRepositories === true,
    status,
  );
  const loading = folders.loading || repositories.loading;
  const rows = buildRows({
    page,
    machines,
    machine,
    recentPaths,
    machinePaths: folders.paths,
    shown: folders.shown,
    repositories: repositories.choices,
    lastCloneParent: previousParent,
    tilde:
      status?.state === "connected" &&
      status.protocol >= PROJECT_DIRECTORY_PROTOCOL,
  });
  return {
    rows,
    activeIndex: visibleActiveIndex(page, rows, loading),
    loading,
    queryError: folders.error ?? repositories.error,
  };
}
