import type { Profile } from "../../domain/Profile";
import type { DeleteDialogState } from "../shared/DeleteDialog";
import type { NameDialogState } from "../shared/NameDialogState";

/** The dialog of a new name for `profile`; `null` in the state while it is closed. */
export interface RenameDialogState extends NameDialogState {
  profile: Profile;
}

/** The confirmation of deleting `profile`; `null` in the state while it is closed. */
export interface DeleteProfileState extends DeleteDialogState {
  profile: Profile;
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
  remove: DeleteProfileState | null;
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
