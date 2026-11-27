import type { FilterFailureKind } from "../../domain/FilterFailure";

/** `changed` - the rules of the filter were saved changed: what is scanned is another now. */
export type FilterEffect = { type: "changed" };

/** One list of a filter - its folders, its files or its masks. */
export interface FilterState {
  status: "loading" | "ready" | "failed";
  /** The rules of the list. */
  items: string[];
  /** The rules of this kind from another filter, acting here too. */
  inherited: string[];
  pickFrom: string | null;
  /** The mask being typed; the lists of paths do not use it. */
  draft: string;
  /** The dialog is open or the rule is being added. */
  adding: boolean;
  /** The rule being taken out. */
  removing: string | null;
  /** Why the last change was refused. */
  error: FilterFailureKind | null;
}

export const initialFilterState: FilterState = {
  status: "loading",
  items: [],
  inherited: [],
  pickFrom: null,
  draft: "",
  adding: false,
  removing: null,
  error: null,
};
