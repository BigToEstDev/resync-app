/** A node of the diff tree as the core sends it (`resync-core/src/diff/node.rs`). */

export type NodeKind = "file" | "folder" | "link";

/** One of the two folders of a pair. */
export type Side = "source" | "destination";

/** Which way a diff was built (`SyncDirection` of the core). */
export type DiffDirection = "oneWay" | "twoWay";

/** Why the two-way sync does not know which side to take: changed on both, or on both with no last sync. */
export type ConflictKind = "bothChanged" | "bothNew";

/**
 * What the sync does to a node: `side` is where it is done - from the other side; one way always the
 * destination. A conflict is not synced until its version is chosen.
 */
export type DiffAction =
  | { type: "add"; side: Side }
  | { type: "delete"; side: Side }
  | { type: "update"; side: Side }
  | { type: "conflict"; kind: ConflictKind }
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

/** How many nodes inside a folder, at any depth, are changed, in conflict or skipped. */
export interface ChangeCounts {
  add: number;
  delete: number;
  update: number;
  conflict: number;
  skip: number;
  /** The added, deleted and updated by the side they are done on. */
  toSource: number;
  toDestination: number;
}

export const NO_CHANGES: ChangeCounts = {
  add: 0,
  delete: 0,
  update: 0,
  conflict: 0,
  skip: 0,
  toSource: 0,
  toDestination: 0,
};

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
  /** The conflict it was built with - also when its version is chosen; `null` - none. */
  conflict: ConflictKind | null;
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

/** The version of a conflict chosen - or back to the conflict: the node anew, and as after a toggle. */
export interface Resolved extends Toggled {
  node: DiffNode;
}

/** A ready diff: its root, how much it syncs and its build - another build is another tree, with other node ids. */
export interface DiffReady {
  root: DiffNode;
  totals: SyncTotals;
  run: number;
  direction: DiffDirection;
}

/** The root of every tree: the pair of folders itself. */
export const ROOT_NODE_ID = 0;

export function hasChanges(counts: ChangeCounts): boolean {
  return counts.add + counts.delete + counts.update + counts.conflict + counts.skip > 0;
}
