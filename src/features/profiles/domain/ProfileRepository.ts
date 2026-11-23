import type { Profile } from "./Profile";

/**
 * The profiles and the active tab, wherever they are kept. Every method fails with a `ProfileFailure`.
 */
export interface ProfileRepository {
  /** In the order of the tabs: as the user arranged them, the newer ones after. */
  list(): Promise<Profile[]>;
  /** Remembers the order of the tabs - the ids of every profile. */
  reorder(ids: string[]): Promise<void>;
  create(name: string): Promise<Profile>;
  /** A new name, unique as at `create`; only its case may change. */
  rename(id: string, name: string): Promise<Profile>;
  delete(id: string): Promise<void>;
  /** The id of the tab active at the last close; may point to a profile deleted since. */
  getActive(): Promise<string | null>;
  setActive(id: string | null): Promise<void>;
}
