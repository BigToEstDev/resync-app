import type { FilterList, FilterView } from "../domain/FilterList";
import { EMPTY_RULES, type FilterRules, type RuleKind } from "../domain/FilterRules";
import { filterCommand } from "./filterCommand";

/** The global filter of the settings: absolute paths and masks, for every profile. */
export class TauriGlobalFilter implements FilterList {
  async load(): Promise<FilterView> {
    const rules = await filterCommand<FilterRules>("settings_filter_get");
    return { rules, inherited: EMPTY_RULES, pickFrom: null };
  }

  add(kind: RuleKind, value: string): Promise<FilterRules> {
    return filterCommand<FilterRules>("settings_filter_add", { kind, value });
  }

  remove(kind: RuleKind, value: string): Promise<FilterRules> {
    return filterCommand<FilterRules>("settings_filter_remove", { kind, value });
  }
}
