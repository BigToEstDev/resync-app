/** Which way the files go: from the source to the destination, or both ways. */
export type SyncDirection = "oneWay" | "twoWay";

/**
 * The two folders of a profile, the way between them and how the sync goes; a folder not chosen yet is
 * `null`.
 */
export interface SyncPair {
  source: string | null;
  destination: string | null;
  direction: SyncDirection;
  /** The differences are shown before the sync; off - the sync goes right after the scan. */
  showDiff: boolean;
}

/** The pair of a new profile: no folders, one way, the differences shown. */
export const EMPTY_PAIR: SyncPair = {
  source: null,
  destination: null,
  direction: "oneWay",
  showDiff: true,
};

export type FolderSide = "source" | "destination";

export function toggledDirection(pair: SyncPair): SyncPair {
  return { ...pair, direction: pair.direction === "oneWay" ? "twoWay" : "oneWay" };
}

export function withShowDiff(pair: SyncPair, showDiff: boolean): SyncPair {
  return { ...pair, showDiff };
}

export function swapped(pair: SyncPair): SyncPair {
  return { ...pair, source: pair.destination, destination: pair.source };
}

export function withFolder(pair: SyncPair, side: FolderSide, path: string): SyncPair {
  return { ...pair, [side]: path };
}

/** The same folders and direction - what is compared and synced; how the sync goes is not part of it. */
export function samePair(a: SyncPair, b: SyncPair): boolean {
  return a.source === b.source && a.destination === b.destination && a.direction === b.direction;
}
