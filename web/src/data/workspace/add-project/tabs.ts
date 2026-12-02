// Host and tab state for the v0.18 Add Project sheet. The existing form
// submission owners stay responsible for their respective wire results.

import type { NodeKey } from "../../../wire/bridge";
import {
  type AddProjectFlowState,
  type AddProjectPage,
  type AddProjectTab,
  currentAddProjectPage,
  openAddProjectFlow,
  openDirectorySearchPage,
  openGithubSearchPage,
  openNewDirectoryNamePage,
  updateCurrentPage,
} from "./model";
import type { FlowRow } from "./rows";

export const ADD_PROJECT_TABS: readonly AddProjectTab[] = [
  "existing",
  "clone",
  "new-folder",
];

export function tabOf(page: AddProjectPage): AddProjectTab | null {
  switch (page.kind) {
    case "directory-search":
      return "existing";
    case "github-search":
    case "github-location":
      return "clone";
    case "new-directory-parent":
    case "new-directory-name":
      return "new-folder";
    case "host":
    case "method":
      return null;
  }
}

export function activateAddProjectTabs(
  state: AddProjectFlowState,
): AddProjectFlowState {
  const page = currentAddProjectPage(state);
  if (page.kind === "host") {
    const first = state.machines[0]?.node;
    return first === undefined ? state : switchAddProjectHost(state, first, "");
  }
  return tabOf(page) === null
    ? switchAddProjectTab(state, "existing", "")
    : state;
}

export function switchAddProjectHost(
  state: AddProjectFlowState,
  node: NodeKey,
  parent: string,
): AddProjectFlowState {
  const page = currentAddProjectPage(state);
  if (
    ("isSubmitting" in page && page.isSubmitting) ||
    !state.machines.some((machine) => machine.node === node)
  )
    return state;
  if (page.kind !== "host" && page.node === node && tabOf(page) !== null)
    return state;
  if (tabOf(page) === null) {
    return switchAddProjectTab(
      openAddProjectFlow({ machines: state.machines, preferred: node }),
      "existing",
      parent,
    );
  }
  return mapPages(state, (draft) => {
    if (draft.kind === "host") return draft;
    const common = { node, error: null, selectedId: null };
    return draft.kind === "github-search" || draft.kind === "new-directory-name"
      ? { ...draft, ...common, parentPath: parent }
      : { ...draft, ...common };
  });
}

export function switchAddProjectTab(
  state: AddProjectFlowState,
  tab: AddProjectTab,
  parent: string,
): AddProjectFlowState {
  const page = currentAddProjectPage(state);
  const current = tabOf(page);
  if (
    page.kind === "host" ||
    tab === current ||
    ("isSubmitting" in page && page.isSubmitting)
  ) {
    return state;
  }
  const tabDrafts =
    current === null
      ? state.tabDrafts
      : { ...state.tabDrafts, [current]: state.pages };
  const initial = openAddProjectFlow({
    machines: state.machines,
    preferred: page.node,
  });
  const saved = tabDrafts?.[tab];
  if (saved !== undefined)
    return { ...state, pages: saved, tabDrafts: tabDrafts ?? {} };
  let next: AddProjectFlowState;
  switch (tab) {
    case "existing":
      next = openDirectorySearchPage(initial, page.node);
      break;
    case "clone":
      next = setAddProjectDestination(
        openGithubSearchPage(initial, page.node),
        parent,
      );
      break;
    case "new-folder":
      next = openNewDirectoryNamePage(initial, page.node, parent);
      break;
  }
  return { ...state, pages: next.pages, tabDrafts: tabDrafts ?? {} };
}

export function setAddProjectDestination(
  state: AddProjectFlowState,
  parentPath: string,
): AddProjectFlowState {
  return updateCurrentPage(state, (page) =>
    page.kind === "github-search" || page.kind === "new-directory-name"
      ? { ...page, parentPath, error: null }
      : page,
  );
}

export function selectAddProjectResult(
  state: AddProjectFlowState,
  row: FlowRow,
): AddProjectFlowState {
  return updateCurrentPage(state, (page) =>
    "isSubmitting" in page && page.isSubmitting
      ? page
      : { ...page, selectedId: row.id },
  );
}

export function visibleActiveIndex(
  page: AddProjectPage,
  rows: readonly FlowRow[],
  pending: boolean,
): number {
  const selected = rows.findIndex(
    (row) => row.id === page.selectedId && !row.disabled,
  );
  if (selected >= 0) return selected;
  return rows.findIndex(
    (row) => !row.disabled && (!pending || row.typed === true),
  );
}

function mapPages(
  state: AddProjectFlowState,
  update: (page: AddProjectPage) => AddProjectPage,
): AddProjectFlowState {
  const saved = state.tabDrafts;
  const tabDrafts: NonNullable<AddProjectFlowState["tabDrafts"]> = {};
  for (const tab of ADD_PROJECT_TABS) {
    const pages = saved?.[tab];
    if (pages !== undefined) tabDrafts[tab] = pages.map(update);
  }
  return { ...state, pages: state.pages.map(update), tabDrafts };
}

// A replacement admission can publish ids identical to the previous host.
export function clearAddProjectSelections(
  state: AddProjectFlowState,
): AddProjectFlowState {
  return mapPages(state, (page) => ({ ...page, selectedId: null }));
}
