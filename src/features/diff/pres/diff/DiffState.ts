import type { DiffFailureKind } from "../../domain/DiffFailure";
import type { DiffNode } from "../../domain/DiffNode";

/**
 * Where the diff of the profile is: asking the core for the kept one, none, being built, shown, or failed
 * with the reason.
 */
export type DiffStatus =
  | { type: "loading" }
  | { type: "idle" }
  | { type: "building"; scanned: number }
  /** `run` - the build of the core: the tree is made anew for each one. */
  | { type: "ready"; root: DiffNode; run: number }
  | { type: "failed"; kind: DiffFailureKind; path: string | null };

export interface DiffState {
  status: DiffStatus;
  /** The unchanged files and folders are shown too. */
  showAll: boolean;
}

export const initialDiffState: DiffState = {
  status: { type: "loading" },
  showAll: false,
};
