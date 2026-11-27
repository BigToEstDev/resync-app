import type { FilterList, FilterView } from "../domain/FilterList";
import type { FilterRules, RuleKind } from "../domain/FilterRules";
import { filterCommand } from "./filterCommand";

/** The profile as the core sends it; the filter needs only a part of its pair. */
interface ProfileDto {
  sync: { source: string | null; filter: FilterRules };
}

/**
 * The filter of a profile: paths from the root of its pair and masks; what of the global filter acts in
 * the pair is inherited. The dialog opens at the source - only a path inside it is taken.
 */
export class TauriProfileFilter implements FilterList {
  constructor(private readonly profileId: string) {}

  async load(): Promise<FilterView> {
    const [profile, inherited] = await Promise.all([
      filterCommand<ProfileDto>("profile_get", { id: this.profileId }),
      filterCommand<FilterRules>("profile_filter_global", { id: this.profileId }),
    ]);
    return { rules: profile.sync.filter, inherited, pickFrom: profile.sync.source };
  }

  async add(kind: RuleKind, value: string): Promise<FilterRules> {
    const profile = await filterCommand<ProfileDto>("profile_filter_add", {
      id: this.profileId,
      kind,
      value,
    });
    return profile.sync.filter;
  }

  async remove(kind: RuleKind, value: string): Promise<FilterRules> {
    const profile = await filterCommand<ProfileDto>("profile_filter_remove", {
      id: this.profileId,
      kind,
      value,
    });
    return profile.sync.filter;
  }
}
