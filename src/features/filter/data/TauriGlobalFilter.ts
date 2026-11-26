import type { FilterFolders, FilterList } from "../domain/FilterList";
import { filterCommand } from "./filterCommand";

/** The global filter of the settings: absolute paths, for every profile. */
export class TauriGlobalFilter implements FilterList {
  async load(): Promise<FilterFolders> {
    const folders = await filterCommand<string[]>("settings_filter_get");
    return { folders, inherited: [], pickFrom: null };
  }

  add(folder: string): Promise<string[]> {
    return filterCommand<string[]>("settings_filter_add", { folder });
  }

  remove(folder: string): Promise<string[]> {
    return filterCommand<string[]>("settings_filter_remove", { folder });
  }
}
