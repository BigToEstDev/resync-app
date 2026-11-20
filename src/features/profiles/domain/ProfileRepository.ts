import type { Profile } from "./Profile";

/**
 * The profiles and the active tab, wherever they are kept. Every method fails with a `ProfileFailure`.
 */
export interface ProfileRepository {
  /** Oldest first - the order of the tabs. */
  list(): Promise<Profile[]>;
  create(name: string): Promise<Profile>;
  delete(id: string): Promise<void>;
  /** The id of the tab active at the last close; may point to a profile deleted since. */
  getActive(): Promise<string | null>;
  setActive(id: string | null): Promise<void>;
}
