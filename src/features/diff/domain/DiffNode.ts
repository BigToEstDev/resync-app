/** A node of the diff tree as the core sends it (`resync-core/src/diff/node.rs`). */

export type NodeKind = "file" | "folder" | "link";

/** What the sync does to a node, the source to the destination. */
export type DiffAction =
  | { type: "add" }
  | { type: "delete" }
  | { type: "update" }
  | { type: "unchanged" }
  | { type: "skip"; reason: "link" }
  | { type: "skip"; reason: "unreadable"; message: string };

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

export interface DiffNode {
  id: number;
  name: string;
  kind: NodeKind;
  action: DiffAction;
  source: FileMeta | null;
  destination: FileMeta | null;
  changes: ChangeCounts;
  hasChildren: boolean;
}

/** A ready diff: its root and its build - another build is another tree, with other node ids. */
export interface DiffReady {
  root: DiffNode;
  run: number;
}

/** The root of every tree: the pair of folders itself. */
export const ROOT_NODE_ID = 0;

export function hasChanges(counts: ChangeCounts): boolean {
  return counts.add + counts.delete + counts.update + counts.skip > 0;
}
