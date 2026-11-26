import type { SyncCardFailureKind } from "../../domain/SyncCardFailure";
import { EMPTY_PAIR, type CardFolder, type SyncPair } from "../../domain/SyncPair";

/** `pairChanged` - the folders or the direction were saved changed: what was compared is no longer it. */
export type SyncCardEffect = { type: "pairChanged" };

/** A failed change: under the field it is about (`field`), or under the card when it is about none. */
export interface SyncCardError {
  field: CardFolder | null;
  kind: SyncCardFailureKind;
}

export interface SyncCardState {
  status: "loading" | "ready" | "failed";
  pair: SyncPair;
  /** The field whose folder dialog is open. */
  picking: CardFolder | null;
  /** A change is being saved: the controls wait. */
  saving: boolean;
  /** The differences are asked to be off: the confirmation is open. */
  confirmingNoDiff: boolean;
  /** «Delete for good» is asked for: the confirmation is open. */
  confirmingPermanent: boolean;
  /** The filter of the profile is open. */
  editingFilter: boolean;
  error: SyncCardError | null;
}

export const initialSyncCardState: SyncCardState = {
  status: "loading",
  pair: EMPTY_PAIR,
  picking: null,
  saving: false,
  confirmingNoDiff: false,
  confirmingPermanent: false,
  editingFilter: false,
  error: null,
};
