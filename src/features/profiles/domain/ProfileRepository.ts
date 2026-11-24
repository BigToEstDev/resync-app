import type { DeletionMode } from "@/core/sync/Deletion";

import type { Profile } from "./Profile";

/**
 * The profiles of a preset and its active tab, wherever they are kept. Every method fails with a
 * `ProfileFailure`.
 */
export interface ProfileRepository {
  /** In the order of the tabs of the preset: as the user arranged them, the newer ones after. */
  list(presetId: string): Promise<Profile[]>;
  /** Remembers the order of the tabs of the preset - the ids of every profile of it. */
  reorder(presetId: string, ids: string[]): Promise<void>;
  /** A new profile in the preset: unique in it, no more than the limit in it. */
  create(presetId: string, name: string): Promise<Profile>;
  /** A new name, unique in its preset as at `create`; only its case may change. */
  rename(id: string, name: string): Promise<Profile>;
  delete(id: string): Promise<void>;
  /** The id of the tab of the preset active at the last close; may point to a profile deleted since. */
  getActive(presetId: string): Promise<string | null>;
  setActive(presetId: string, id: string | null): Promise<void>;
  /** Every profile of every preset gets the mode of the deleted files; `syncBusy` while one is synced. */
  setDeletionOfAll(deletion: DeletionMode): Promise<void>;
}
