import type { DiffFailureKind } from "../../domain/DiffFailure";
import type { CheckState, DiffNode, SyncTotals } from "../../domain/DiffNode";
import type { SyncFailure, SyncProgress, SyncReport } from "../../domain/SyncReport";

/**
 * Where the diff of the profile is: asking the core for the kept one, none, being built, shown, being
 * synced, or failed with the reason.
 */
export type DiffStatus =
  | { type: "loading" }
  | { type: "idle" }
  | { type: "building"; scanned: number }
  /** `run` - the build of the core: the tree is made anew for each one. */
  | { type: "ready"; root: DiffNode; run: number; totals: SyncTotals }
  /** The tree stays shown, its checkboxes wait. */
  | { type: "syncing"; root: DiffNode; run: number; progress: SyncProgress }
  | { type: "failed"; kind: DiffFailureKind; path: string | null };

/** The failures of the last sync; the folders changed since the diff - the sync did not start. */
export type DiffDialog = { type: "failures"; failures: SyncFailure[] } | { type: "outdated" };

export interface DiffState {
  status: DiffStatus;
  /** The unchanged files and folders are shown too. */
  showAll: boolean;
  /** The checkboxes of the loaded nodes by id, as the core sent them - updated by every toggle. */
  checks: Record<number, CheckState | null>;
  /** A toggle is on its way: the sync waits for it. */
  toggling: boolean;
  /** How the last sync ended; shown until the next diff. */
  lastSync: SyncReport | null;
  dialog: DiffDialog | null;
}

export const initialDiffState: DiffState = {
  status: { type: "loading" },
  showAll: false,
  checks: {},
  toggling: false,
  lastSync: null,
  dialog: null,
};
