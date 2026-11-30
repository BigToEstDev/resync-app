import type { SyncProgress, SyncReport } from "./SyncReport";

/** The sync of a profile's diff, done by the core. Every method fails with a `DiffFailure`. */
export interface SyncRepository {
  /**
   * The files the sync of the diff `run` deletes or replaces, when they are much of a side and the
   * settings warn of it - asked about before `run`; `null` - nothing to ask. Nothing is done.
   */
  check(profileId: string, run: number): Promise<number | null>;
  /**
   * Syncs the included part of the diff `run`; the removed go to the trash. `onProgress` gets how far it
   * is. Fails with `diffOutdated` when the folders changed since the diff - nothing is done then. The
   * diff is forgotten after it. Fails with `massDeletion` when it deletes or replaces much of a side and
   * the settings warn of it - unless `massDeletionConfirmed`; nothing is done, the diff stays ready.
   */
  run(
    profileId: string,
    run: number,
    massDeletionConfirmed: boolean,
    onProgress: (progress: SyncProgress) => void,
  ): Promise<SyncReport>;
  /** Stops the sync before its next step. */
  cancel(profileId: string): Promise<void>;
}
