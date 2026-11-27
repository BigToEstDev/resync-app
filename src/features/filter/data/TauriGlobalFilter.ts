import type { FilterFolders, FilterList } from "../domain/FilterList";
import type { FilterRules } from "../domain/FilterRules";
import { filterCommand } from "./filterCommand";

/** The global filter of the settings: absolute paths, for every profile. */
export class TauriGlobalFilter implements FilterList {
  async load(): Promise<FilterFolders> {
    const rules = await filterCommand<FilterRules>("settings_filter_get");
    return { folders: rules.folders, inherited: [], pickFrom: null };
  }

  async add(folder: string): Promise<string[]> {
    const rules = await filterCommand<FilterRules>("settings_filter_add", {
      kind: "folder",
      value: folder,
    });
    return rules.folders;
  }

  async remove(folder: string): Promise<string[]> {
    const rules = await filterCommand<FilterRules>("settings_filter_remove", {
      kind: "folder",
      value: folder,
    });
    return rules.folders;
  }
}
