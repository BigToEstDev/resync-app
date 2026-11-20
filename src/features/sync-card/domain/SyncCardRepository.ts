import type { SyncPair } from "./SyncPair";

/** What the card of a profile shows and changes. Every method fails with a `SyncCardFailure`. */
export interface SyncCardRepository {
  get(profileId: string): Promise<SyncPair>;
  /** Saves the pair and returns it as saved; `samePath` / `nestedPath` - not saved. */
  update(profileId: string, pair: SyncPair): Promise<SyncPair>;
}
