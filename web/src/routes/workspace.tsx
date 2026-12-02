import type { ReactElement } from "react";

import { nodeIdOf, nodeKeyOf, workspaceIdOf } from "../bridge/ids";
import { useWhere } from "../data/where";
import { DirectoryWorkspace } from "../features/projects/directory-workspace";
import { Banner } from "../ui/kit";

export function WorkspacePage(): ReactElement {
  const where = useWhere();
  const node = nodeKeyOf(where.segments[1] ?? "");
  const owner = nodeIdOf(where.segments[2] ?? "");
  const workspace = workspaceIdOf(where.segments[3] ?? "");
  if (node === null || owner === null || workspace === null) {
    return (
      <div className="page">
        <Banner tone="error">No workspace has this address.</Banner>
      </div>
    );
  }
  return (
    <DirectoryWorkspace
      key={`${node}:${owner}:${workspace}`}
      node={node}
      owner={owner}
      workspace={workspace}
    />
  );
}
