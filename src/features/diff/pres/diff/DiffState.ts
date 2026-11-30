import type { DiffFailureKind } from "../../domain/DiffFailure";
import type {
  ChangeCounts,
  CheckState,
  DiffDirection,
  DiffNode,
  SyncTotals,
} from "../../domain/DiffNode";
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
  /** The tree stays shown, its checkboxes wait; `root` is `null` - synced without showing the tree. */
  | { type: "syncing"; root: DiffNode | null; run: number; progress: SyncProgress }
  | { type: "failed"; kind: DiffFailureKind; path: string | null };

/**
 * The failures of the last sync; the folders changed since the diff - the sync did not start; the sync
 * deletes or replaces `count` files - it waits to be confirmed, then syncs the diff `run` (`root` - the
 * tree shown, `null` - none).
 */
export type DiffDialog =
  | { type: "failures"; failures: SyncFailure[] }
  | { type: "outdated" }
  | { type: "massDeletion"; count: number; root: DiffNode | null; run: number };

export interface DiffState {
  status: DiffStatus;
  /** The way the shown diff was built: its tree shows the actions so. */
  direction: DiffDirection;
  /** The profile syncs both ways, as the card has it: the differences can be updated (`refreshing`). */
  twoWay: boolean;
  /** «Compare anew» is on its way: what the last sync left is being forgotten. */
  refreshing: boolean;
  /** The differences are shown before the sync; off - the button scans and syncs at once. */
  showDiff: boolean;
  /** The card says the profile may not be scanned or synced now: a folder not chosen, an error shown. */
  blocked: boolean;
  /** The unchanged files and folders are shown too. */
  showAll: boolean;
  /** The checkboxes of the loaded nodes by id, as the core sent them - updated by every toggle. */
  checks: Record<number, CheckState | null>;
  /** What below each loaded node is synced - its counts without the excluded; updated with `checks`. */
  included: Record<number, ChangeCounts>;
  /** A toggle is on its way: the sync waits for it. */
  toggling: boolean;
  /** The core is asked whether the sync deletes much, before it starts: the sync waits for it. */
  checking: boolean;
  /** The conflict whose version is being chosen: the sync and the menus wait for it. */
  resolving: number | null;
  /**
   * The folders the tree loads anew - the node of a chosen conflict and the folder it is in; `seq` grows
   * with each.
   */
  reload: { seq: number; folders: number[] } | null;
  /** The node being added to the filter of the profile; the diff is scanned anew after it. */
  addingToFilter: number | null;
  /** How the last sync ended; shown until the next diff. */
  lastSync: SyncReport | null;
  dialog: DiffDialog | null;
}

export const initialDiffState: DiffState = {
  status: { type: "loading" },
  direction: "oneWay",
  twoWay: false,
  refreshing: false,
  showDiff: true,
  blocked: true,
  showAll: false,
  checks: {},
  included: {},
  toggling: false,
  checking: false,
  resolving: null,
  reload: null,
  addingToFilter: null,
  lastSync: null,
  dialog: null,
};
