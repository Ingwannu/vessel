import "./schedule-run-history.css";

import { useEffect, useState, type ReactElement } from "react";
import { useFleet } from "../../context";
import type { MachineSchedules } from "../../data/schedules/machine-schedules";
import { type ScheduleRow, scheduleTitle } from "../../data/schedules/rows";
import { useStore } from "../../data/store";
import { Button, Dialog, Spinner } from "../../ui/kit";
import {
  SCHEDULE_RUN_OUTPUT_PROTOCOL,
  type RunNumber,
  type ScheduleRun,
} from "../../wire/proto";

interface HistoryProps {
  row: ScheduleRow;
  schedules: MachineSchedules;
  close: () => void;
}

type Result =
  { kind: "ready"; runs: readonly ScheduleRun[] } | { kind: "failed" };

export function ScheduleRunHistory({
  row,
  schedules,
  close,
}: HistoryProps): ReactElement {
  const fleet = useFleet();
  const connection = useStore(schedules.store, (reads) => {
    const source = reads.machines.get(row.node);
    return source?.generation === row.generation &&
      source.connection?.state === "connected"
      ? source.connection
      : undefined;
  });
  const [attempt, retry] = useState(() => Symbol());
  const [settled, settle] = useState<{
    attempt: symbol;
    result: Result;
  } | null>(null);
  const [number, select] = useState<RunNumber | null>(null);
  const result = settled?.attempt === attempt ? settled.result : null;

  useEffect(() => {
    if (connection === undefined) return;
    let active = true;
    const finish = (result: Result) => {
      const current = schedules.store.get().machines.get(row.node);
      if (
        active &&
        current?.generation === row.generation &&
        current.connection === connection
      )
        settle({ attempt, result });
    };
    const output = admitsOutput(
      connection.protocol,
      SCHEDULE_RUN_OUTPUT_PROTOCOL,
    );
    void fleet.bridge
      .call(row.node, "schedule.runs", {
        schedule: row.info.id,
        ...(output ? { output_for: connection.node.id } : {}),
      })
      .then(
        ({ runs }) => {
          finish({ kind: "ready", runs });
        },
        () => {
          finish({ kind: "failed" });
        },
      );
    return () => {
      active = false;
    };
  }, [attempt, connection, fleet, row, schedules]);

  return (
    <Dialog
      title={`${scheduleTitle(row.info)} runs`}
      onClose={close}
      footer={
        <>
          {connection !== undefined && result !== null ? (
            <Button
              onClick={() => {
                retry(Symbol());
              }}
            >
              Refresh
            </Button>
          ) : null}
          <Button onClick={close}>Close</Button>
        </>
      }
    >
      {connection === undefined ? (
        <p>The original schedule connection is unavailable.</p>
      ) : result === null ? (
        <Spinner label="Loading schedule runs" size={16} />
      ) : result.kind === "failed" ? (
        <p>Could not load schedule runs.</p>
      ) : (
        <RunRows runs={result.runs} number={number} select={select} />
      )}
    </Dialog>
  );
}

function admitsOutput(protocol: number, floor: number | null): boolean {
  return floor !== null && protocol >= floor;
}

function RunRows({
  runs,
  number,
  select,
}: {
  runs: readonly ScheduleRun[];
  number: RunNumber | null;
  select: (number: RunNumber | null) => void;
}): ReactElement {
  if (number !== null) {
    const selected = runs.find((run) => run.number === number);
    return (
      <div className="schedule-run-detail">
        <Button
          onClick={() => {
            select(null);
          }}
        >
          Back to runs
        </Button>
        {selected === undefined ? (
          <p>This run is no longer in history.</p>
        ) : (
          <>
            <p>
              Run {selected.number} · {outcomeLabel(selected)}
            </p>
            {selected.output == null ? (
              <p>No retained output for this run.</p>
            ) : (
              <section aria-label="Run output">
                <pre>{selected.output}</pre>
              </section>
            )}
          </>
        )}
      </div>
    );
  }
  if (runs.length === 0) return <p>No runs yet.</p>;
  return (
    <ul className="schedule-run-list">
      {runs.map((run) => (
        <li key={run.number}>
          <Button
            onClick={() => {
              select(run.number);
            }}
          >
            Run {run.number}
          </Button>
          <span>{outcomeLabel(run)}</span>
          <time dateTime={run.at}>{new Date(run.at).toLocaleString()}</time>
        </li>
      ))}
    </ul>
  );
}

function outcomeLabel(run: ScheduleRun): string {
  switch (run.outcome.outcome) {
    case "making":
      return "Starting";
    case "started":
      return "Running";
    case "waiting":
      return "Waiting";
    case "finished":
      return "Finished";
    case "prompted":
      return "Prompted";
    case "skipped":
      return "Skipped";
    case "failed":
      return "Failed";
    case "interrupted":
      return "Interrupted";
    case "unknown":
      return "Unknown";
  }
}
