/** A node of the diff tree as the core sends it (`resync-core/src/diff/node.rs`). */

export type NodeKind = "file" | "folder" | "link";

/** What the sync does to a node, the source to the destination. */
export type DiffAction =
  | { type: "add" }
  | { type: "delete" }
  | { type: "update" }
  | { type: "unchanged" }
  | { type: "skip"; reason: "link" }
  | { type: "skip"; reason: "unreadable"; message: string }
  /** A folder of a filter - not looked into - or a file of it: nothing done to it on either side; not counted. */
  | { type: "skip"; reason: "filtered" };

export type ActionType = DiffAction["type"];

export interface FileMeta {
  size: number;
  /** Milliseconds since 1970; `null` - the file system gives no time. */
  modifiedMs: number | null;
}

/** How many nodes inside a folder, at any depth, are changed or skipped. */
export interface ChangeCounts {
  add: number;
  delete: number;
  update: number;
  skip: number;
}

/** The checkbox of a node, of itself and all it holds: the core keeps what is excluded. */
export type CheckState = "included" | "excluded" | "partial";

export interface DiffNode {
  id: number;
  name: string;
  kind: NodeKind;
  action: DiffAction;
  source: FileMeta | null;
  destination: FileMeta | null;
  changes: ChangeCounts;
  /** `changes` without the excluded - what below it is synced. */
  included: ChangeCounts;
  hasChildren: boolean;
  /** `null` - nothing to sync in it: no checkbox. */
  check: CheckState | null;
}

/** How much the included part of a diff syncs: the changed nodes and the bytes to copy. */
export interface SyncTotals {
  items: number;
  bytes: number;
}

/** The checkboxes changed by a toggle: of the node and the folders above it, the node first. */
export interface Toggled {
  nodes: { id: number; check: CheckState | null; included: ChangeCounts }[];
  totals: SyncTotals;
}

/** A ready diff: its root, how much it syncs and its build - another build is another tree, with other node ids. */
export interface DiffReady {
  root: DiffNode;
  totals: SyncTotals;
  run: number;
}

/** The root of every tree: the pair of folders itself. */
export const ROOT_NODE_ID = 0;

export function hasChanges(counts: ChangeCounts): boolean {
  return counts.add + counts.delete + counts.update + counts.skip > 0;
}
