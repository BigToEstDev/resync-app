import type { DeletionMode } from "@/core/sync/Deletion";

/**
 * The mode of the deleted files of every profile - what the settings give all of them at once. Fails with
 * `syncBusy` while a profile is synced.
 */
export interface ProfilesDeletion {
  /** Every profile of every preset; their versions folders stay as they are. */
  setDeletionOfAll(deletion: DeletionMode): Promise<void>;
}
