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
  /** In the order of the tabs. */
  profiles: Profile[];
  activeId: string | null;
  /** A profile is being synced: the tabs do not switch, no profile is created or deleted. */
  locked: boolean;
  create: CreateDialogState | null;
  remove: DeleteDialogState | null;
}

export const initialProfilesState: ProfilesState = {
  status: "loading",
  profiles: [],
  activeId: null,
  locked: false,
  create: null,
  remove: null,
};
