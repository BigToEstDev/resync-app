import { useTranslation } from "react-i18next";

import { useAppContainer } from "@/app/AppContainerContext";
import { useProcessor } from "@/core/mvi/useProcessor";
import { SettingCard } from "@/features/settings/pres/dialog/SettingCard";

import { FilterListView } from "../list/FilterListView";
import { FilterProcessor } from "../list/FilterProcessor";

/**
 * The section «Filter» of the settings: the folders not synced in any profile. Kept apart from the
 * settings, with its own processor; a change - every card reads anew, every diff is forgotten
 * (`filterChanges`).
 */
export function GlobalFilterSection() {
  const { t } = useTranslation(["filter", "settings"]);
  const { globalFilter, folderPicker, filterChanges, errorLog } = useAppContainer();
  const [state, processor] = useProcessor(
    () =>
      new FilterProcessor(
        globalFilter,
        "folder",
        { type: "picker", picker: folderPicker },
        errorLog,
      ),
    (effect) => {
      if (effect.type === "changed") filterChanges.notify();
    },
  );

  return (
    <SettingCard
      title={t("settings:filter_title")}
      description={t("settings:filter_description")}
      stacked
    >
      <FilterListView state={state} processor={processor} emptyText={t("empty_global")} />
    </SettingCard>
  );
}
