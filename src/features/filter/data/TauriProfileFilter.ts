import type { FilterFolders, FilterList } from "../domain/FilterList";
import type { FilterRules } from "../domain/FilterRules";
import { filterCommand } from "./filterCommand";

/** The profile as the core sends it; the filter needs only a part of its pair. */
interface ProfileDto {
  sync: { source: string | null; filter: FilterRules };
}

/**
 * The filter of a profile: paths from the root of its pair; the folders of the global filter inside its
 * folders are inherited. The dialog opens at the source - only a folder inside it is taken.
 */
export class TauriProfileFilter implements FilterList {
  constructor(private readonly profileId: string) {}

  async load(): Promise<FilterFolders> {
    const [profile, inherited] = await Promise.all([
      filterCommand<ProfileDto>("profile_get", { id: this.profileId }),
      filterCommand<FilterRules>("profile_filter_global", { id: this.profileId }),
    ]);
    return {
      folders: profile.sync.filter.folders,
      inherited: inherited.folders,
      pickFrom: profile.sync.source,
    };
  }

  async add(folder: string): Promise<string[]> {
    const profile = await filterCommand<ProfileDto>("profile_filter_add", {
      id: this.profileId,
      kind: "folder",
      value: folder,
    });
    return profile.sync.filter.folders;
  }

  async remove(folder: string): Promise<string[]> {
    const profile = await filterCommand<ProfileDto>("profile_filter_remove", {
      id: this.profileId,
      kind: "folder",
      value: folder,
    });
    return profile.sync.filter.folders;
  }
}
