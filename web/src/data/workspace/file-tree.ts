// The Files tab's tree as rows for a windowed list: the folders opened so
// far, each listed once by the node (`file.list`, folders first, at most
// 5,000 entries a folder), flattened in order with their depth.
//
// [Decision Log]
// - Purpose: agent-orchestrator's file tree, which lists a folder when it
//   is opened, not the whole repository up front.
// - Constraint: a repository may hold hundreds of thousands of files; a
//   folder's listing is bounded and says `more`; the page draws a window
//   of rows (`useWindow`).
// - Choice: the listings by folder path, the open folders as a set, and a
//   pure flattening into rows; a listing that has not arrived yet is one
//   "loading" row under its folder, which the drawn window asks for.
// - Cost: a folder closed and opened again is not listed again until the
//   tab refreshes; a file an agent adds meanwhile shows on the refresh.

import type { ExplorerSort } from "../../wire/bridge";
import type { DirEntry, DirListing, RelPath } from "../../wire/proto";

/** What is known of one folder's entries. */
export type Listing =
  | { kind: "loading" }
  | { kind: "listed"; listing: DirListing }
  | { kind: "failed"; message: string };

/** One row of the tree. */
export type TreeRow =
  | {
      kind: "entry";
      key: string;
      path: RelPath;
      entry: DirEntry;
      depth: number;
      open: boolean;
    }
  | { kind: "loading"; key: string; dir: RelPath; depth: number }
  | {
      kind: "failed";
      key: string;
      dir: RelPath;
      message: string;
      depth: number;
    }
  | { kind: "more"; key: string; depth: number }
  | { kind: "hidden"; key: string; depth: number }
  | { kind: "empty"; key: string; depth: number }
  /** A name being typed: a new entry's, or one renamed in its place. */
  | {
      kind: "edit";
      key: string;
      depth: number;
      entry: "file" | "dir";
      initial: string;
    };

/** A name being typed in the tree (Paseo's EntryNameInputRow): a new file
 * or folder in `parent`, or `path` renamed. */
export type TreeEdit =
  | { kind: "create"; parent: RelPath; entry: "file" | "dir" }
  | { kind: "rename"; path: RelPath; entry: "file" | "dir"; name: string };

/** `name` inside `dir` (`""`: the root). */
export function childPath(dir: RelPath, name: string): RelPath {
  return dir === "" ? name : `${dir}/${name}`;
}

/** The folder `path` is in (`""`: the root). */
export function parentOf(path: RelPath): RelPath {
  const at = path.lastIndexOf("/");
  return at < 0 ? "" : path.slice(0, at);
}

/** When an entry last changed and its size (`file.inspect`), for the
 * Modified and Size orders; `null` where the node did not say. */
export interface EntryFacts {
  modified: number | null;
  size: number | null;
}

/** How the tree orders a folder's entries, and the facts it orders by
 * (by path; empty for Name). */
export interface Sorting {
  by: ExplorerSort;
  facts: ReadonlyMap<RelPath, EntryFacts>;
}

const BY_NAME: Sorting = { by: "name", facts: new Map() };

/** `entries` of folder `dir` in Paseo's explorer order (tree.ts
 * `sortExplorerEntries`): folders first, then by name, by last change
 * (newest first) or by size (largest first); an entry with no fact goes
 * last, and ties keep the node's order. */
export function sortedEntries(
  entries: readonly DirEntry[],
  dir: RelPath,
  sorting: Sorting,
): DirEntry[] {
  const fact = (entry: DirEntry, key: keyof EntryFacts): number =>
    sorting.facts.get(childPath(dir, entry.name))?.[key] ?? -Infinity;
  return [...entries].sort((a, b) => {
    const folderA = a.kind === "dir";
    if (folderA !== (b.kind === "dir")) return folderA ? -1 : 1;
    switch (sorting.by) {
      case "name":
        return a.name.localeCompare(b.name);
      case "modified":
      case "size": {
        const key = sorting.by;
        const [x, y] = [fact(b, key), fact(a, key)];
        return x === y ? 0 : x > y ? 1 : -1;
      }
    }
  });
}

/** The rows of the tree under `dir`, `depth` deep. */
export function treeRows(
  listings: ReadonlyMap<RelPath, Listing>,
  open: ReadonlySet<RelPath>,
  sorting: Sorting = BY_NAME,
  dir: RelPath = "",
  depth = 0,
  showHidden = true,
): TreeRow[] {
  const listing = listings.get(dir);
  if (listing === undefined || listing.kind === "loading") {
    return [{ kind: "loading", key: `loading:${dir}`, dir, depth }];
  }
  if (listing.kind === "failed") {
    return [
      {
        kind: "failed",
        key: `failed:${dir}`,
        dir,
        message: listing.message,
        depth,
      },
    ];
  }
  const rows: TreeRow[] = [];
  if (listing.listing.entries.length === 0) {
    rows.push({ kind: "empty", key: `empty:${dir}`, depth });
  }
  const entries = showHidden
    ? listing.listing.entries
    : listing.listing.entries.filter((entry) => !entry.name.startsWith("."));
  if (entries.length === 0 && listing.listing.entries.length > 0) {
    rows.push({ kind: "hidden", key: `hidden:${dir}`, depth });
  }
  for (const entry of sortedEntries(entries, dir, sorting)) {
    const path = childPath(dir, entry.name);
    const isOpen = entry.kind === "dir" && open.has(path);
    rows.push({ kind: "entry", key: path, path, entry, depth, open: isOpen });
    if (isOpen) {
      rows.push(
        ...treeRows(listings, open, sorting, path, depth + 1, showHidden),
      );
    }
  }
  if (listing.listing.more) {
    rows.push({ kind: "more", key: `more:${dir}`, depth });
  }
  return rows;
}

/** The folders on the way to `path`, outermost first (to open them). */
export function foldersOf(path: RelPath): RelPath[] {
  const parts = path.split("/");
  return parts
    .slice(0, -1)
    .map((_, index) => parts.slice(0, index + 1).join("/"));
}

/** `path` in the folder `folder` on the node, as the node writes paths
 * (Paseo's Copy path: the workspace root joined): a Windows folder keeps
 * its backslashes. */
export function absolutePath(folder: string, path: RelPath): string {
  const windows = folder.includes("\\") && !folder.includes("/");
  const separator = windows ? "\\" : "/";
  const base = folder.replace(/[\\/]+$/, "");
  if (path === "") return base === "" ? separator : base;
  const relative = windows ? path.replaceAll("/", "\\") : path;
  return `${base}${separator}${relative}`;
}

/** `rows` with `edit`'s name row: a new entry's first in its folder (the
 * root's at the top), a renamed one in the entry's place. */
export function withEdit(
  rows: readonly TreeRow[],
  edit: TreeEdit | null,
): TreeRow[] {
  if (edit === null) return [...rows];
  if (edit.kind === "rename") {
    return rows.map((row) =>
      row.kind === "entry" && row.path === edit.path
        ? {
            kind: "edit",
            key: `edit:${edit.path}`,
            depth: row.depth,
            entry: edit.entry,
            initial: edit.name,
          }
        : row,
    );
  }
  const at =
    edit.parent === ""
      ? -1
      : rows.findIndex(
          (row) => row.kind === "entry" && row.path === edit.parent,
        );
  const parent = at < 0 ? null : rows[at];
  const depth = parent?.kind === "entry" ? parent.depth + 1 : 0;
  const row: TreeRow = {
    kind: "edit",
    key: `edit:${edit.parent}/`,
    depth,
    entry: edit.entry,
    initial: "",
  };
  return [...rows.slice(0, at + 1), row, ...rows.slice(at + 1)];
}

/** Why `name` cannot name an entry (Paseo's file explorer service's
 * words), or `null`. */
export function nameProblem(name: string): string | null {
  const trimmed = name.trim();
  if (trimmed === "" || trimmed === "." || trimmed === "..") {
    return "Invalid name";
  }
  return /[\\/]/.test(trimmed) ? "Name cannot contain path separators" : null;
}

/** Whether `path` is `dir` or inside it. */
export function isWithin(path: RelPath, dir: RelPath): boolean {
  return path === dir || path.startsWith(`${dir}/`);
}

/** The open folders once `from` is renamed `to` (Paseo's
 * replaceExplorerPathPrefix over its expanded paths). */
export function renamedOpen(
  open: ReadonlySet<RelPath>,
  from: RelPath,
  to: RelPath,
): Set<RelPath> {
  return new Set(
    [...open].map((path) =>
      isWithin(path, from) ? `${to}${path.slice(from.length)}` : path,
    ),
  );
}

/** The open folders after collapsing or deleting a whole branch. */
export function withoutWithin(
  open: ReadonlySet<RelPath>,
  gone: RelPath,
): Set<RelPath> {
  return new Set([...open].filter((path) => !isWithin(path, gone)));
}

/** Paseo's sort trigger's words (`workspace.fileExplorer.sort`). */
export const SORT_WORDS: Readonly<Record<ExplorerSort, string>> = {
  name: "Name",
  modified: "Modified",
  size: "Size",
};

/** The order after `sort` in Paseo's cycle: Name, Modified, Size. */
export function nextSort(sort: ExplorerSort): ExplorerSort {
  switch (sort) {
    case "name":
      return "modified";
    case "modified":
      return "size";
    case "size":
      return "name";
  }
}
