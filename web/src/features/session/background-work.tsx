import "./background-work.css";

import { useEffect, useRef, useState } from "react";

import { useFleet, useFleetState } from "../../context";
import {
  canFollowBackgroundWork,
  followBackgroundWork,
  readBackgroundWork,
  stopBackgroundWork,
} from "../../data/background-work";
import { Button, Popover } from "../../ui/kit";
import type { NodeKey } from "../../wire/bridge";
import type {
  BackgroundMonitor,
  ChangeWatchId,
  SessionInfo,
} from "../../wire/proto";

const LABEL = "Background work";

export function BackgroundWork({
  node,
  session,
}: {
  node: NodeKey;
  session: SessionInfo;
}) {
  const known = useFleetState((state) => state.statuses[node]);
  if (
    known?.state !== "connected" ||
    !canFollowBackgroundWork(known.protocol) ||
    (session.marks?.archived_at ?? null) !== null
  ) {
    return null;
  }
  return (
    <MonitorPanel
      key={`${known.node.id}:${session.id}`}
      node={node}
      session={session.id}
    />
  );
}

function MonitorPanel({
  node,
  session,
}: {
  node: NodeKey;
  session: SessionInfo["id"];
}) {
  const fleet = useFleet();
  const online = useFleetState((state) => state.link.kind === "open");
  const [open, setOpen] = useState(false);
  const [rows, setRows] = useState<BackgroundMonitor[] | null>(null);
  const [readError, setReadError] = useState<string | null>(null);
  const [stopError, setStopError] = useState<string | null>(null);
  const [stopping, setStopping] = useState<ChangeWatchId | null>(null);
  const following = useRef<AbortController | null>(null);
  const stopped = useRef<AbortController | null>(null);

  useEffect(() => {
    if (!online || !open || stopping !== null) return;
    const controller = new AbortController();
    following.current = controller;
    void followBackgroundWork(
      (known) => readBackgroundWork(fleet, node, session, known),
      (result) => {
        if (result.ok) {
          setRows(result.value.monitors);
          setReadError(null);
        } else {
          setReadError(result.problem.message);
        }
      },
      controller.signal,
    );
    return () => {
      controller.abort();
    };
  }, [fleet, node, online, open, session, stopping]);

  useEffect(() => () => stopped.current?.abort(), [node, session]);

  function stop(watch: ChangeWatchId) {
    if (
      !online ||
      stopped.current !== null ||
      rows?.some((row) => row.watch === watch) !== true
    )
      return;
    following.current?.abort();
    const request = new AbortController();
    stopped.current = request;
    setStopping(watch);
    setStopError(null);
    void stopBackgroundWork(fleet, node, session, watch).then((result) => {
      if (request.signal.aborted) return;
      stopped.current = null;
      if (result.ok) {
        setRows((last) => last?.filter((row) => row.watch !== watch) ?? null);
      } else {
        setStopError(result.problem.message);
      }
      setStopping(null);
    });
  }

  return (
    <div className="chat-monitor-trigger">
      <Popover
        title={LABEL}
        trigger={<Button>{LABEL}</Button>}
        side="top"
        align="end"
        open={open}
        onOpenChange={setOpen}
      >
        {readError !== null && <p role="status">{readError}</p>}
        {stopError !== null && <p role="status">{stopError}</p>}
        {rows === null && readError === null && (
          <p role="status">Loading monitors…</p>
        )}
        {rows?.length === 0 && <p>No background monitors</p>}
        <ul className="chat-monitor-list">
          {rows?.map((row) => (
            <li key={row.watch}>
              <span>
                {row.url}
                {row.stale && <small>Waiting for data</small>}
              </span>
              <Button
                disabled={!online || stopping !== null}
                onClick={() => {
                  stop(row.watch);
                }}
              >
                {stopping === row.watch ? "Stopping…" : "Stop"}
              </Button>
            </li>
          ))}
        </ul>
      </Popover>
    </div>
  );
}
