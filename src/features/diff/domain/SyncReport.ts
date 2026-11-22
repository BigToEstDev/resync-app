/** The sync of a diff as the core reports it (`resync-core/src/sync/run.rs`). */

/** How far a sync is: the changed nodes and the bytes done, of all. */
export interface SyncProgress {
  itemsDone: number;
  itemsTotal: number;
  bytesDone: number;
  bytesTotal: number;
}

export const NO_SYNC_PROGRESS: SyncProgress = {
  itemsDone: 0,
  itemsTotal: 0,
  bytesDone: 0,
  bytesTotal: 0,
};

/** Why one node was not synced: it changed since the diff, or the system's message. */
export type SyncFailureReason = { type: "changed" } | { type: "io"; message: string };

export type SyncFailure = SyncFailureReason & {
  /** From the root of the pair. */
  path: string;
};

/** How a sync ended: it goes on past a node that fails; a cancelled one keeps what was done. */
export interface SyncReport {
  done: number;
  failures: SyncFailure[];
  cancelled: boolean;
}

/** The share of a sync done, 0..100: by the bytes, by the nodes when there is nothing to copy. */
export function progressPercent(progress: SyncProgress): number {
  const { itemsDone, itemsTotal, bytesDone, bytesTotal } = progress;
  if (bytesTotal > 0) return Math.min(100, (bytesDone / bytesTotal) * 100);
  return itemsTotal > 0 ? Math.min(100, (itemsDone / itemsTotal) * 100) : 0;
}
