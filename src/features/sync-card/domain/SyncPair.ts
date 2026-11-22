/** Which way the files go: from the source to the destination, or both ways. */
export type SyncDirection = "oneWay" | "twoWay";

/** The two folders of a profile and the way between them; a folder not chosen yet is `null`. */
export interface SyncPair {
  source: string | null;
  destination: string | null;
  direction: SyncDirection;
}

export type FolderSide = "source" | "destination";

export function toggledDirection(pair: SyncPair): SyncPair {
  return { ...pair, direction: pair.direction === "oneWay" ? "twoWay" : "oneWay" };
}

export function swapped(pair: SyncPair): SyncPair {
  return { ...pair, source: pair.destination, destination: pair.source };
}

export function withFolder(pair: SyncPair, side: FolderSide, path: string): SyncPair {
  return { ...pair, [side]: path };
}

export function samePair(a: SyncPair, b: SyncPair): boolean {
  return a.source === b.source && a.destination === b.destination && a.direction === b.direction;
}
