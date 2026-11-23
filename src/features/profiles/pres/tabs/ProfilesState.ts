import type { Profile } from "../../domain/Profile";
import type { ProfileFailureKind } from "../../domain/ProfileFailure";

/** A dialog asking for the name of a profile; `null` in the state while it is closed. */
export interface NameDialogState {
  name: string;
  submitting: boolean;
  error: ProfileFailureKind | null;
}

/** The dialog of a new name for `profile`; `null` in the state while it is closed. */
export interface RenameDialogState extends NameDialogState {
  profile: Profile;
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
  /** A profile is being synced: the tabs do not switch, no profile is created, renamed or deleted. */
  locked: boolean;
  create: NameDialogState | null;
  rename: RenameDialogState | null;
  remove: DeleteDialogState | null;
}

export const initialProfilesState: ProfilesState = {
  status: "loading",
  profiles: [],
  activeId: null,
  locked: false,
  create: null,
  rename: null,
  remove: null,
};
