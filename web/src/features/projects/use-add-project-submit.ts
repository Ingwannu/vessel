// The Add project sheet's calls (TRACKER 234): one at a time, the page's
// progress while it runs, its words when it fails; on success the sheet
// closes on the project (plan difference 6).

import { useLayoutEffect, useRef } from "react";

import type { Fleet } from "../../data/fleet";
import type { Submitted } from "../../data/workspace/add-project/calls";
import { setAddProjectPageStatus } from "../../data/workspace/add-project/editing";
import type {
  AddProjectFlowState,
  AddProjectPage,
} from "../../data/workspace/add-project/model";
import { addProjectRequest } from "../../data/workspace/add-project/request";
import {
  followProjectClone,
  tookProject,
} from "../../data/workspace/project-store";
import { wantedPlace } from "../../data/workspace/wanted-place";
import type { NodeKey } from "../../wire/bridge";
import { useNewSession } from "../shell/use-new-session";

export type Submit = (
  kind: AddProjectPage["kind"],
  call: () => Promise<Submitted>,
) => void;

export function useAddProjectSubmit(
  fleet: Fleet,
  node: NodeKey | null,
  page: AddProjectPage["kind"],
  parent: string | null,
  setState: (
    update: (current: AddProjectFlowState) => AddProjectFlowState,
  ) => void,
  onClose: () => void,
): { submit: Submit; leavePage: () => void } {
  const newSession = useNewSession();
  const busy = useRef(false);
  const owner = useRef<symbol | null>(null);
  useLayoutEffect(
    () => () => {
      owner.current = null;
    },
    [node, page, parent],
  );
  const submit: Submit = (kind, call) => {
    if (node === null || busy.current) return;
    const status = fleet.store.get().statuses[node];
    const opening = addProjectRequest.get();
    if (status?.state !== "connected" || opening === null) return;
    busy.current = true;
    const ticket = Symbol();
    owner.current = ticket;
    setState((current) =>
      setAddProjectPageStatus(current, kind, {
        isSubmitting: true,
        error: null,
      }),
    );
    void call().then(async (result) => {
      const ownsPage = () =>
        owner.current === ticket && addProjectRequest.get() === opening;
      if (kind === "new-directory-name" && !ownsPage()) {
        busy.current = false;
        return;
      }
      let project = null;
      let error = result.ok ? null : result.message;
      if (fleet.store.get().statuses[node] !== status) {
        error = "The selected machine disconnected";
      } else if (result.ok) {
        project = result.value;
        tookProject(fleet, node, project);
        if (project.state.state === "cloning") {
          const watched = await followProjectClone(fleet, node, project);
          project = watched.ok ? watched.value : null;
          error = watched.ok ? null : watched.problem.message;
        }
      }
      busy.current = false;
      if (!ownsPage()) return;
      owner.current = null;
      if (fleet.store.get().statuses[node] !== status)
        error = "The selected machine disconnected";
      if (error === null && project?.state.state === "ready") {
        onClose();
        wantedPlace.set({ node, project: project.id });
        newSession(node);
        return;
      }
      if (error === null && project?.state.state === "clone_failed") {
        error = project.state.message;
      }
      setState((current) =>
        setAddProjectPageStatus(current, kind, {
          isSubmitting: false,
          error:
            error === null || error === ""
              ? "Unable to clone repository"
              : error,
        }),
      );
    });
  };
  return {
    submit,
    leavePage: () => {
      owner.current = null;
    },
  };
}
