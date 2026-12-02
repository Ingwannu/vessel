// Forms retain their mutation and watcher contracts across the shared Add Project tabs.

import "./add-project-flow.css";

import { type ReactElement, useState } from "react";

import { useFleet, useFleetState } from "../../context";
import { currentPlatform } from "../../data/shortcuts/platform";
import { useStore } from "../../data/store";
import {
  setAddProjectPageInput,
  setNewDirectoryName,
} from "../../data/workspace/add-project/editing";
import {
  type AddProjectFlowState,
  type AddProjectTab,
  applyAvailableMachines,
  currentAddProjectPage,
  openAddProjectFlow,
} from "../../data/workspace/add-project/model";
import {
  addProjectRequest,
  closeAddProject,
} from "../../data/workspace/add-project/request";
import {
  type FlowRow,
  pageInput,
  pagePlaceholder,
  pageTitle,
} from "../../data/workspace/add-project/rows";
import {
  activateAddProjectTabs,
  clearAddProjectSelections,
  selectAddProjectResult,
  setAddProjectDestination,
  switchAddProjectHost,
  switchAddProjectTab,
  tabOf,
} from "../../data/workspace/add-project/tabs";
import { FlowSheet } from "../../ui/kit";
import type { NodeKey } from "../../wire/bridge";
import { type NodeId, PROJECT_DIRECTORY_PROTOCOL } from "../../wire/proto";
import {
  type ChoiceContext,
  chooseRow,
  createDirectory,
} from "./add-project-choose";
import {
  AddProjectDestination,
  AddProjectNavigation,
  AddProjectSubmitControls,
  addProjectKeyboard,
  useAddProjectFocus,
} from "./add-project-navigation";
import { useAddProjectMachines } from "./add-project-machines";
import { AddProjectResults } from "./add-project-results";
import { useAddProjectSubmit } from "./use-add-project-submit";
import { useAddProjectResults } from "./use-add-project-results";

/** Where the last clone on each machine went (Paseo's
 * `lastCloneParentByHost`, kept for the page's life). */
const lastCloneParent = new Map<NodeId, string>();

/** The open sheet, keyed by its request so a new opening starts fresh. */
export function AddProjectFlowHost(): ReactElement | null {
  const request = useStore(addProjectRequest, (value) => value);
  if (request === null) return null;
  return (
    <AddProjectFlow
      key={request.id}
      preferred={request.preferred}
      onClose={closeAddProject}
    />
  );
}

function AddProjectFlow({
  preferred,
  onClose,
}: {
  preferred: NodeKey | undefined;
  onClose: () => void;
}): ReactElement {
  const fleet = useFleet();
  const statuses = useFleetState((state) => state.statuses);
  const machines = useAddProjectMachines();
  const [state, setState] = useState<AddProjectFlowState>(() =>
    activateAddProjectTabs(
      openAddProjectFlow({
        machines,
        ...(preferred === undefined ? {} : { preferred }),
      }),
    ),
  );
  const [seen, setSeen] = useState(machines);
  if (seen !== machines) {
    setSeen(machines);
    setState(
      activateAddProjectTabs(
        applyAvailableMachines(state, machines, preferred),
      ),
    );
  }

  const page = currentAddProjectPage(state);
  const node = page.kind === "host" ? null : page.node;
  const machine = state.machines.find((each) => each.node === node) ?? null;
  const status = node === null ? undefined : statuses[node];
  const connection = status?.state === "connected" ? status : null;
  const hostId = connection?.node.id ?? null;
  const protocol = connection?.protocol ?? 0;
  const [selectedConnection, setSelectedConnection] = useState(connection);
  if (selectedConnection !== connection) {
    setSelectedConnection(connection);
    setState(clearAddProjectSelections);
  }
  const tab = tabOf(page);
  const previousParent =
    hostId === null ? null : (lastCloneParent.get(hostId) ?? null);
  const defaultParent =
    previousParent ?? (protocol >= PROJECT_DIRECTORY_PROTOCOL ? "~" : "");
  const submitting = "isSubmitting" in page && page.isSubmitting;
  const enabled =
    status?.state === "connected" &&
    (tab === "existing"
      ? machine?.canAddProject === true
      : tab === "clone"
        ? machine?.canCloneGithubRepositories === true
        : machine?.canCreateDirectory === true);
  const { rows, activeIndex, loading, queryError } = useAddProjectResults(
    fleet,
    page,
    state.machines,
    machine,
    status,
    previousParent,
  );
  const parent = page.kind === "new-directory-name" ? page.parentPath : null;
  const { submit, leavePage } = useAddProjectSubmit(
    fleet,
    node,
    page.kind,
    parent,
    setState,
    onClose,
  );

  const close = (): void => {
    leavePage();
    onClose();
  };
  const switchTab = (next: AddProjectTab): void => {
    setState((current) => switchAddProjectTab(current, next, defaultParent));
  };
  const switchHost = (next: NodeKey): void => {
    const host = statuses[next];
    if (host?.state !== "connected") return;
    const location =
      lastCloneParent.get(host.node.id) ??
      (host.protocol >= PROJECT_DIRECTORY_PROTOCOL ? "~" : "");
    setState((current) => switchAddProjectHost(current, next, location));
  };
  const context: ChoiceContext = {
    fleet,
    node,
    page,
    setState,
    submit,
    onClose: close,
    lastCloneParent,
    hostId,
  };
  const choose = (row: FlowRow): void => {
    if (row.action.kind === "machine") switchHost(row.action.node);
    else if (
      row.action.kind === "add-path" ||
      row.action.kind === "repository"
    ) {
      setState((current) => selectAddProjectResult(current, row));
    } else chooseRow(row, context);
  };

  const activeRow = rows[activeIndex];
  const destination =
    page.kind === "github-search" ? (page.parentPath ?? defaultParent) : parent;
  const hasDestination = destination !== null && destination.trim() !== "";
  const primaryEnabled =
    enabled &&
    !submitting &&
    (page.kind === "new-directory-name"
      ? hasDestination && page.name.trim() !== ""
      : activeRow !== undefined && (tab !== "clone" || hasDestination));
  const primary = (): void => {
    if (
      !primaryEnabled ||
      node === null ||
      fleet.store.get().statuses[node] !== connection
    )
      return;
    if (page.kind === "new-directory-name") createDirectory(context);
    else if (activeRow !== undefined)
      chooseRow(activeRow, {
        ...context,
        page:
          page.kind === "github-search" && destination !== null
            ? { ...page, parentPath: destination }
            : page,
      });
  };

  const onKeyDown = addProjectKeyboard({
    platform: currentPlatform(),
    tab,
    submitting,
    rows,
    activeIndex,
    switchTab,
    primary,
    choose,
    select: (row) => {
      setState((current) => selectAddProjectResult(current, row));
    },
  });

  const { field, panel, active } = useAddProjectFocus(
    page.kind,
    activeIndex,
    rows.length,
  );
  const placeholder = pagePlaceholder(page);
  return (
    <FlowSheet
      label="Add project"
      title={tab === null ? pageTitle(page) : "Add project"}
      navigation={
        tab === null ? undefined : (
          <AddProjectNavigation
            tab={tab}
            node={node}
            machines={state.machines}
            submitting={submitting}
            onTab={switchTab}
            onHost={switchHost}
          />
        )
      }
      onEscape={close}
      onClose={close}
      onKeyDown={onKeyDown}
      popupRef={panel}
      fieldRef={field}
      initialFocus={() => field.current ?? panel.current}
      field={
        placeholder === null
          ? undefined
          : {
              value: pageInput(page),
              placeholder,
              disabled: submitting,
              onChange: (value) => {
                setState((current) =>
                  currentAddProjectPage(current).kind === "new-directory-name"
                    ? setNewDirectoryName(current, value)
                    : setAddProjectPageInput(current, value),
                );
              },
            }
      }
      footer={
        <AddProjectSubmitControls
          tab={tab}
          enabled={primaryEnabled}
          submitting={submitting}
          primary={primary}
        />
      }
    >
      {destination === null ? null : (
        <AddProjectDestination
          destination={destination}
          submitting={submitting}
          onChange={(value) => {
            setState((current) => setAddProjectDestination(current, value));
          }}
        />
      )}
      <AddProjectResults
        page={page}
        machine={machine}
        rows={rows}
        activeIndex={activeIndex}
        activeRef={active}
        loading={loading}
        queryError={queryError}
        onChoose={choose}
      />
    </FlowSheet>
  );
}
