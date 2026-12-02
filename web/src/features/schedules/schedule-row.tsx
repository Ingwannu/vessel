import { useState } from "react";
import { useFleet } from "../../context";
import type { MachineSchedules } from "../../data/schedules/machine-schedules";
import { editable } from "../../data/schedules/form";
import {
  isHeartbeat,
  rowActions,
  type ScheduleAction,
  type ScheduleRow,
  type ScheduleStatus,
  scheduleMeta,
  scheduleTarget,
  scheduleTitle,
} from "../../data/schedules/rows";
import {
  projectAt,
  projectIn,
  useProjects,
} from "../../data/workspace/project-store";
import {
  Badge,
  Button,
  IconButton,
  Menu,
  MenuItem,
  MenuSeparator,
  ProviderMark,
  Row,
} from "../../ui/kit";
import type { IconName } from "../../ui/kit";
import type { HarnessRef, SessionInfo } from "../../wire/proto";

import { ScheduleRunHistory } from "./schedule-run-history";

const NO_SESSIONS: readonly SessionInfo[] = [];

const ACTIONS = {
  pause: { icon: "pause", label: "Pause schedule", pending: "Pausing…" },
  resume: { icon: "play", label: "Resume schedule", pending: "Resuming…" },
  run: { icon: "play", label: "Run now", pending: "Starting…" },
} satisfies Record<
  Exclude<ScheduleAction, "delete">,
  { icon: IconName; label: string; pending: string }
>;

function providerMark(harness: HarnessRef | undefined) {
  if (typeof harness !== "string") return { icon: "bot" as const };
  switch (harness) {
    case "claude-code":
      return { node: <ProviderMark name="claude" size={16} /> };
    case "codex":
      return { node: <ProviderMark name="codex" size={16} /> };
    case "open-code":
      return { node: <ProviderMark name="opencode" size={16} /> };
    case "gemini":
      return { icon: "bot" as const };
  }
}

export function ScheduleListRow({
  row,
  schedules,
  state,
  sessions,
  now,
  machine,
  act,
  open,
}: {
  row: ScheduleRow;
  schedules: MachineSchedules;
  state: ScheduleStatus;
  sessions: readonly SessionInfo[] | undefined;
  now: number;
  machine: string | null;
  act: (action: ScheduleAction) => void;
  open: () => void;
}) {
  const fleet = useFleet();
  const [history, setHistory] = useState<ScheduleRow | null>(null);
  const spec =
    row.info.definition.target.kind === "new_session"
      ? row.info.definition.target.spec
      : null;
  const projects = useProjects(fleet, spec === null ? null : row.node);
  const project =
    spec?.place?.kind === "project"
      ? projectIn(projects, spec.place.project)
      : projectAt(projects, spec?.cwd);
  const target = scheduleTarget(
    row.info,
    sessions ?? NO_SESSIONS,
    project?.name ?? null,
  );
  const heartbeat = isHeartbeat(row.info);
  const title = scheduleTitle(row.info);
  const facts = scheduleMeta(row.info, machine, now, row.pending, state);
  const allowed = rowActions(row.info, state);
  const cadenceAction =
    row.pending === "pause" || row.pending === "resume"
      ? row.pending
      : row.info.state.state === "paused"
        ? "resume"
        : "pause";
  const actions: Exclude<ScheduleAction, "delete">[] = heartbeat
    ? []
    : [cadenceAction, "run"];
  const canEdit = editable(row.info) || row.heartbeatRoute !== undefined;
  const noun = heartbeat ? "heartbeat" : "schedule";
  const openLabel = `${canEdit ? "Edit" : "View"} ${noun} ${title}`;
  return (
    <>
      <Row
        mark={providerMark(target.harness)}
        title={
          <button
            type="button"
            className="row-link"
            aria-label={openLabel}
            disabled={row.pending !== undefined}
            onClick={open}
          >
            {title}
          </button>
        }
        detail={{
          description: (
            <>
              <div>{target.label}</div>
              <div className="row-meta">{facts.join(" · ")}</div>
            </>
          ),
        }}
        control={
          <span className="schedule-row-controls">
            <Badge
              tone={
                state === "Active"
                  ? "ok"
                  : state === "Target gone" || state === "Creator gone"
                    ? "danger"
                    : "neutral"
              }
            >
              {state}
            </Badge>
            <Button
              variant="ghost"
              size="sm"
              aria-label={`View runs for ${title}`}
              onClick={() => {
                setHistory(row);
              }}
            >
              View runs
            </Button>
          </span>
        }
        menu={
          <Menu
            align="end"
            width="actions"
            trigger={<IconButton label={`Actions for ${title}`} icon="more" />}
          >
            <MenuItem
              icon={canEdit ? "edit" : "read"}
              disabled={row.pending !== undefined}
              onSelect={open}
            >
              {canEdit ? "Edit" : "View"} {noun}
            </MenuItem>
            {actions.map((action) => (
              <MenuItem
                key={action}
                icon={ACTIONS[action].icon}
                disabled={
                  row.pending !== undefined || !allowed.includes(action)
                }
                onSelect={() => {
                  act(action);
                }}
              >
                {row.pending === action
                  ? ACTIONS[action].pending
                  : ACTIONS[action].label}
              </MenuItem>
            ))}
            <MenuSeparator />
            <MenuItem
              icon="trash"
              tone="danger"
              disabled={row.pending !== undefined}
              onSelect={() => {
                act("delete");
              }}
            >
              Delete {heartbeat ? "heartbeat" : "schedule"}
            </MenuItem>
          </Menu>
        }
      />
      {history === null ? null : (
        <ScheduleRunHistory
          row={history}
          schedules={schedules}
          close={() => {
            setHistory(null);
          }}
        />
      )}
    </>
  );
}
