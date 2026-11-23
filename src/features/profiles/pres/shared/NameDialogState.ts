import type { ProfileFailureKind } from "../../domain/ProfileFailure";

/** A dialog asking for the name of a profile or a preset; `null` in a state while it is closed. */
export interface NameDialogState {
  name: string;
  submitting: boolean;
  error: ProfileFailureKind | null;
}
