import {
  type KeyboardEvent,
  type ReactElement,
  useEffect,
  useRef,
} from "react";

import { moveAddProjectSelection } from "../../data/workspace/add-project/editing";
import type {
  AddProjectMachine,
  AddProjectTab,
} from "../../data/workspace/add-project/model";
import type { FlowRow } from "../../data/workspace/add-project/rows";
import { ADD_PROJECT_TABS } from "../../data/workspace/add-project/tabs";
import { Button, FlowHint, Segmented, Select, TextField } from "../../ui/kit";
import type { NodeKey } from "../../wire/bridge";

const labels: Record<AddProjectTab, string> = {
  existing: "Existing",
  clone: "Clone",
  "new-folder": "New folder",
};

function tabFromKey(event: KeyboardEvent, mac: boolean): AddProjectTab | null {
  const mod = mac
    ? event.metaKey && !event.ctrlKey
    : event.ctrlKey && !event.metaKey;
  if (!mod || event.shiftKey || event.altKey) return null;
  return ADD_PROJECT_TABS[["1", "2", "3"].indexOf(event.key)] ?? null;
}

export function AddProjectNavigation({
  tab,
  node,
  machines,
  submitting,
  onTab,
  onHost,
}: {
  tab: AddProjectTab;
  node: NodeKey | null;
  machines: AddProjectMachine[];
  submitting: boolean;
  onTab: (tab: AddProjectTab) => void;
  onHost: (node: NodeKey) => void;
}): ReactElement {
  return (
    <>
      <Segmented
        label="Add project method"
        value={tab}
        options={ADD_PROJECT_TABS.map((value) => ({
          value,
          label: labels[value],
          disabled: submitting && value !== tab,
        }))}
        onChange={onTab}
      />
      {machines.length > 1 ||
      (machines.length === 1 && node !== machines[0]?.node) ? (
        <Select
          aria-label="Machine"
          value={node}
          disabled={submitting}
          options={machines.map((machine) => ({
            value: machine.node,
            label: machine.label,
          }))}
          onChange={onHost}
        />
      ) : null}
    </>
  );
}

interface KeyboardActions {
  platform: string;
  tab: AddProjectTab | null;
  submitting: boolean;
  rows: readonly FlowRow[];
  activeIndex: number;
  switchTab: (tab: AddProjectTab) => void;
  primary: () => void;
  choose: (row: FlowRow) => void;
  select: (row: FlowRow) => void;
}

export function addProjectKeyboard(
  actions: KeyboardActions,
): (event: KeyboardEvent) => void {
  const {
    tab,
    submitting,
    rows,
    activeIndex,
    switchTab,
    primary,
    choose,
    select,
  } = actions;
  return (event) => {
    const nextTab = tabFromKey(event, actions.platform === "mac");
    if (nextTab !== null && tab !== null) {
      event.preventDefault();
      if (!submitting) switchTab(nextTab);
      return;
    }
    if (
      event.metaKey ||
      event.ctrlKey ||
      event.altKey ||
      event.shiftKey ||
      submitting
    )
      return;
    const target = event.target instanceof HTMLElement ? event.target : null;
    if (event.key === "Enter") {
      if (
        target !== null &&
        target.closest(
          "button, select, a[href], [role=radio], [role=combobox]",
        ) !== null
      )
        return;
      const row = rows[activeIndex];
      if (tab === null && row !== undefined) choose(row);
      else primary();
      event.preventDefault();
      return;
    }
    if (event.key !== "ArrowDown" && event.key !== "ArrowUp") return;
    if (
      rows.length === 0 ||
      (target !== null &&
        target.closest("[role=radiogroup], [role=combobox]") !== null)
    )
      return;
    event.preventDefault();
    const next = moveAddProjectSelection(
      activeIndex,
      rows.map((row) => !row.disabled),
      event.key === "ArrowDown" ? "next" : "previous",
    );
    const row = rows[next];
    if (row !== undefined && !row.disabled) select(row);
  };
}

export function AddProjectSubmitControls({
  tab,
  enabled,
  submitting,
  primary,
}: {
  tab: AddProjectTab | null;
  enabled: boolean;
  submitting: boolean;
  primary: () => void;
}): ReactElement {
  return (
    <>
      <FlowHint keys="↑↓" action="Navigate" />
      <FlowHint keys="⏎" action="Submit" />
      <FlowHint keys="Esc" action="Close" />
      {tab === null ? null : (
        <Button
          disabled={!enabled}
          busy={submitting}
          variant="primary"
          onClick={primary}
        >
          {tab === "existing"
            ? "Open project"
            : tab === "clone"
              ? "Clone project"
              : "Create folder"}
        </Button>
      )}
    </>
  );
}

export function AddProjectDestination({
  destination,
  submitting,
  onChange,
}: {
  destination: string;
  submitting: boolean;
  onChange: (value: string) => void;
}): ReactElement {
  return (
    <TextField
      aria-label="Destination directory"
      value={destination}
      disabled={submitting}
      onChange={onChange}
    />
  );
}

export function useAddProjectFocus(
  page: string,
  activeIndex: number,
  length: number,
) {
  // The field takes focus on each page; the active row stays in view.
  const field = useRef<HTMLInputElement>(null);
  const panel = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const timer = setTimeout(() => {
      (field.current ?? panel.current)?.focus();
    }, 0);
    return () => {
      clearTimeout(timer);
    };
  }, [page]);
  const active = useRef<HTMLButtonElement>(null);
  useEffect(() => {
    active.current?.scrollIntoView({ block: "nearest" });
  }, [activeIndex, length]);

  return { field, panel, active };
}
