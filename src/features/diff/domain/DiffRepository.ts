import type { DiffNode, DiffReady, Resolved, Side, Toggled } from "./DiffNode";

/** The diff of a profile's folders, kept by the core. Every method fails with a `DiffFailure`. */
export interface DiffRepository {
  /**
   * Scans the folders and keeps their diff. `onProgress` gets the number of entries read so far. A build
   * started for the profile before is cancelled; this one fails with `cancelled` when it is cancelled or
   * replaced.
   */
  build(profileId: string, onProgress: (scanned: number) => void): Promise<DiffReady>;
  /** The diff kept since it was built; `null` - none, or still being built. */
  current(profileId: string): Promise<DiffReady | null>;
  /** The children of a folder of the ready diff; the unchanged ones only with `withUnchanged`. */
  children(profileId: string, nodeId: number, withUnchanged: boolean): Promise<DiffNode[]>;
  /** Checks or unchecks a node of the diff `run`, with all it holds. */
  toggle(profileId: string, run: number, nodeId: number): Promise<Toggled>;
  /**
   * Chooses the version of a conflict of the diff `run`: `winner` - the side kept, `null` - back to the
   * conflict. A folder chosen over a file is read first.
   */
  resolve(profileId: string, run: number, nodeId: number, winner: Side | null): Promise<Resolved>;
  /**
   * Adds the node of the diff `run` to the profile's filter - a folder or a file by its path from the root
   * of the pair - and forgets the diff: what is scanned is another now.
   */
  addToFilter(profileId: string, run: number, nodeId: number): Promise<void>;
  /**
   * Forgets what the last two-way sync left - the folders were replaced or restored: the next diff goes as
   * the first one, which deletes nothing. The diff is forgotten too.
   */
  forgetLastSync(profileId: string): Promise<void>;
  /** Stops the build and forgets the diff. */
  cancel(profileId: string): Promise<void>;
}
