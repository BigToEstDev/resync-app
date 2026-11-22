import type { SyncCardFailureKind } from "../../domain/SyncCardFailure";
import type { FolderSide, SyncPair } from "../../domain/SyncPair";

/** `pairChanged` - the folders or the direction were saved changed: what was compared is no longer it. */
export type SyncCardEffect = { type: "pairChanged" };

/** A failed change: under the field it is about (`side`), or under the card when it is about none. */
export interface SyncCardError {
  side: FolderSide | null;
  kind: SyncCardFailureKind;
}

export interface SyncCardState {
  status: "loading" | "ready" | "failed";
  pair: SyncPair;
  /** The side whose folder dialog is open. */
  picking: FolderSide | null;
  /** A change is being saved: the controls wait. */
  saving: boolean;
  error: SyncCardError | null;
}

export const initialSyncCardState: SyncCardState = {
  status: "loading",
  pair: { source: null, destination: null, direction: "oneWay" },
  picking: null,
  saving: false,
  error: null,
};
