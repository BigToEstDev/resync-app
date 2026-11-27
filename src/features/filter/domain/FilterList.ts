import type { FilterRules, RuleKind } from "./FilterRules";

/** A filter as its screen shows it. */
export interface FilterView {
  /** The rules of this filter, each list in the order they were added. */
  rules: FilterRules;
  /** The rules of another filter that act here too - shown, not changed here. */
  inherited: FilterRules;
  /** Where the dialog of a folder or a file opens; `null` - where the system opens it. */
  pickFrom: string | null;
}

/**
 * One filter of what is not synced: the global one or a profile's. Every method fails with a
 * `FilterFailure`; a change returns the rules as saved.
 */
export interface FilterList {
  load(): Promise<FilterView>;
  add(kind: RuleKind, value: string): Promise<FilterRules>;
  remove(kind: RuleKind, value: string): Promise<FilterRules>;
}
