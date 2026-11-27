import { useAppContainer } from "@/app/AppContainerContext";

import { FilterTabs } from "../tabs/FilterTabs";

/**
 * The section «Filter» of the settings: what is not synced in any profile - folders, files, masks, each on
 * its tab. Kept apart from the settings, with its own processors; a change - every card reads anew, every
 * diff is forgotten (`filterChanges`).
 */
export function GlobalFilterSection() {
  const { globalFilter, filterChanges } = useAppContainer();
  return (
    <FilterTabs
      scope="global"
      createFilter={() => globalFilter}
      onChanged={() => filterChanges.notify()}
    />
  );
}
