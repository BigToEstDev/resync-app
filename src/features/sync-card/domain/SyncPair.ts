import { DEFAULT_DELETION_MODE, type DeletionMode } from "@/core/sync/Deletion";
import { EMPTY_RULES, sameRules, type FilterRules } from "@/features/filter/domain/FilterRules";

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
  /** Where the deleted and the replaced files go. */
  deletion: DeletionMode;
  /** The versions folder - used with `versioning`, kept while another mode is chosen. */
  versions: string | null;
  /**
   * What is not synced, from the root of the pair - changed only through the filter of the profile;
   * a save of the card keeps it as the core has it.
   */
  filter: FilterRules;
}

/** The pair of a new profile: no folders, one way, the differences shown, to the trash. */
export const EMPTY_PAIR: SyncPair = {
  source: null,
  destination: null,
  direction: "oneWay",
  showDiff: true,
  deletion: DEFAULT_DELETION_MODE,
  versions: null,
  filter: EMPTY_RULES,
};

export type FolderSide = "source" | "destination";

/** A folder field of the card: a side of the pair or the versions folder. */
export type CardFolder = FolderSide | "versions";

export function toggledDirection(pair: SyncPair): SyncPair {
  return { ...pair, direction: pair.direction === "oneWay" ? "twoWay" : "oneWay" };
}

export function withShowDiff(pair: SyncPair, showDiff: boolean): SyncPair {
  return { ...pair, showDiff };
}

export function withDeletion(pair: SyncPair, deletion: DeletionMode): SyncPair {
  return { ...pair, deletion };
}

export function swapped(pair: SyncPair): SyncPair {
  return { ...pair, source: pair.destination, destination: pair.source };
}

export function withFolder(pair: SyncPair, folder: CardFolder, path: string): SyncPair {
  return { ...pair, [folder]: path };
}

/**
 * The same folders, direction and filter - what is compared and synced; how the sync goes (the
 * differences shown, where the deleted go) is not part of it.
 */
export function samePair(a: SyncPair, b: SyncPair): boolean {
  return (
    a.source === b.source &&
    a.destination === b.destination &&
    a.direction === b.direction &&
    sameRules(a.filter, b.filter)
  );
}

/** Whether every folder the pair needs is chosen: both sides, and the versions folder when used. */
export function foldersChosen(pair: SyncPair): boolean {
  return (
    pair.source !== null &&
    pair.destination !== null &&
    (pair.deletion !== "versioning" || pair.versions !== null)
  );
}
