import { useTranslation } from "react-i18next";

import { SettingCard } from "./SettingCard";

/**
 * How the sync works - read only for now: the files are compared by their time and size, the only way
 * there is (docs: plan/steps/arc/step_4.md, П 1).
 */
export function SyncSection() {
  const { t } = useTranslation("settings");

  return (
    <div className="grid gap-3">
      <SettingCard title={t("compare_title")} description={t("compare_description")}>
        <span className="inline-flex h-8 items-center rounded-lg bg-secondary px-2.5 text-sm font-medium text-secondary-foreground">
          {t("compare_time_size")}
        </span>
      </SettingCard>
    </div>
  );
}
