// The sidebar grouped by status (the Display menu's "Status"; Paseo's
// five status buckets), each session with its machine.

import { Link } from "@tanstack/react-router";
import { Fragment, useMemo } from "react";

import { useFleetState } from "../../context";
import { prefs } from "../../data/prefs";
import { sidebarStatuses, type SessionMark as Mark } from "../../data/sidebar";
import { useStore } from "../../data/store";
import { useWhere } from "../../data/where";
import type { AgentStateBucket } from "../../wire/proto";
import { BranchChip } from "../workspace/branch-chip";
import { useLabels } from "../workspace-labels/use-labels";
import { SessionMark } from "./session-mark";
import { rowClass } from "./sidebar";
import { SidebarViewMenu } from "./sidebar-view-menu";
import {
  sessionOn,
  SidebarTrailingSlot,
  statForSession,
} from "./sidebar-trailing";
import { useDiffStats } from "./use-diff-stats";

const BUCKET_MARK = {
  needs_input: "needs-you",
  failed: "failed",
  working: "working",
  review: "idle",
  done: "idle",
} satisfies Record<AgentStateBucket, Mark>;

export function SidebarStatuses() {
  const where = useWhere();
  const state = useFleetState((value) => value);
  const view = useStore(prefs, (value) => value.values.sidebar);
  const { state: labels } = useLabels();
  const stats = useDiffStats();
  const groups = useMemo(() => sidebarStatuses(state, view), [state, view]);
  const [place, node, id] = where.segments;
  return (
    <>
      <div className="side-label">
        <span>Sessions</span>
        <SidebarViewMenu />
      </div>
      <div className="side-scroll">
        {groups.length === 0 ? <p className="side-empty">No sessions</p> : null}
        {groups.map((group) => (
          <Fragment key={group.bucket}>
            <div className="side-status">{group.label}</div>
            {group.sessions.map((session) => (
              <Link
                key={`${session.node}/${session.id}`}
                className={rowClass(
                  place === "sessions" &&
                    node === session.node &&
                    id === session.id,
                  group.bucket === "review" ? " sub unread" : " sub",
                )}
                to="/sessions/$node/$id"
                params={{ node: session.node, id: session.id }}
              >
                <span className="slot">
                  <SessionMark
                    mark={BUCKET_MARK[group.bucket]}
                    unread={group.bucket === "review"}
                  />
                </span>
                <span className="label">{session.title}</span>
                <BranchChip branch={session.branch} />
                <span className="side-machine">{session.machine}</span>
                <SidebarTrailingSlot
                  trailing={view.trailing}
                  activity={session.activity}
                  stat={statForSession(
                    labels,
                    stats,
                    session.node,
                    sessionOn(state.sessions[session.node], session.id),
                  )}
                />
              </Link>
            ))}
            {group.more > 0 ? (
              <Link className="nav-item more" to="/sessions">
                {group.more} more
              </Link>
            ) : null}
          </Fragment>
        ))}
      </div>
    </>
  );
}
