/**
 * How the user left the diff of a profile, to show it the same way on return to the profile's tab. The
 * open folders and the scroll belong to one build (`run`): another build has other node ids.
 */
export interface DiffView {
  showAll: boolean;
  /** The build the folders and the scroll are of; `null` - none. */
  run: number | null;
  /** The ids of the open folders. */
  expanded: string[];
  scrollTop: number;
}

export const DEFAULT_DIFF_VIEW: DiffView = {
  showAll: false,
  run: null,
  expanded: [],
  scrollTop: 0,
};

/** The views of the diffs by profile, while the app runs. */
export interface DiffViewStore {
  get(profileId: string): DiffView;
  set(profileId: string, view: DiffView): void;
}
