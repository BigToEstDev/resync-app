import type { Profile } from "../../domain/Profile";
import type { ProfileFailureKind } from "../../domain/ProfileFailure";

/** The dialog of a new profile; `null` in the state while it is closed. */
export interface CreateDialogState {
  name: string;
  submitting: boolean;
  error: ProfileFailureKind | null;
}

/** The confirmation of deleting a profile; `null` in the state while it is closed. */
export interface DeleteDialogState {
  profile: Profile;
  deleting: boolean;
  error: ProfileFailureKind | null;
}

export interface ProfilesState {
  status: "loading" | "ready" | "failed";
  /** Oldest first - the order of the tabs. */
  profiles: Profile[];
  activeId: string | null;
  create: CreateDialogState | null;
  remove: DeleteDialogState | null;
}

export const initialProfilesState: ProfilesState = {
  status: "loading",
  profiles: [],
  activeId: null,
  create: null,
  remove: null,
};
