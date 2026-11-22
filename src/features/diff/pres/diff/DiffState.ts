import type { DiffFailureKind } from "../../domain/DiffFailure";
import type { DiffNode } from "../../domain/DiffNode";

/** Where the diff of the profile is: none yet, being built, shown, or failed with the reason. */
export type DiffStatus =
  | { type: "idle" }
  | { type: "building"; scanned: number }
  /** `run` - which build it is: the tree is made anew for each one. */
  | { type: "ready"; root: DiffNode; run: number }
  | { type: "failed"; kind: DiffFailureKind; path: string | null };

export interface DiffState {
  status: DiffStatus;
  /** The unchanged files and folders are shown too. */
  showAll: boolean;
}

export const initialDiffState: DiffState = {
  status: { type: "idle" },
  showAll: false,
};
