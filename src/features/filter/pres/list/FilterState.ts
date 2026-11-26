import type { FilterFailureKind } from "../../domain/FilterFailure";

/** `changed` - the folders of the filter were saved changed: what is scanned is another now. */
export type FilterEffect = { type: "changed" };

export interface FilterState {
  status: "loading" | "ready" | "failed";
  folders: string[];
  inherited: string[];
  pickFrom: string | null;
  /** The folder dialog is open or the chosen folder is being added. */
  adding: boolean;
  /** The folder being taken out. */
  removing: string | null;
  /** Why the last change was refused. */
  error: FilterFailureKind | null;
}

export const initialFilterState: FilterState = {
  status: "loading",
  folders: [],
  inherited: [],
  pickFrom: null,
  adding: false,
  removing: null,
  error: null,
};
