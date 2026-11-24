import { useTranslation } from "react-i18next";

import { Label } from "@/components/ui/label";
import { RadioGroup, RadioGroupItem } from "@/components/ui/radio-group";
import {
  DELETION_MODES,
  VERSION_NAMINGS,
  type DeletionMode,
  type VersionNaming,
} from "@/core/sync/Deletion";

import type { AppSettings } from "../../domain/AppSettings";
import { PermanentDialog } from "./PermanentDialog";
import { SettingCard } from "./SettingCard";
import type { SettingsProcessor } from "./SettingsProcessor";

const DELETION_KEYS = {
  permanent: { title: "deletion_permanent", hint: "deletion_permanent_hint" },
  trash: { title: "deletion_trash", hint: "deletion_trash_hint" },
  versioning: { title: "deletion_versioning", hint: "deletion_versioning_hint" },
} as const satisfies Record<DeletionMode, { title: string; hint: string }>;

const NAMING_KEYS = {
  replace: { title: "naming_replace", hint: "naming_replace_hint" },
  timestampFile: { title: "naming_timestamp_file", hint: "naming_timestamp_file_hint" },
  timestampFolder: { title: "naming_timestamp_folder", hint: "naming_timestamp_folder_hint" },
} as const satisfies Record<VersionNaming, { title: string; hint: string }>;

/**
 * How the sync works: the files are compared by their time and size - the only way there is (docs:
 * plan/steps/arc/step_4.md, П 1); where the deleted and the replaced files go, how the versions are named.
 */
export function SyncSection({
  settings,
  confirmingPermanent,
  processor,
}: {
  settings: AppSettings;
  confirmingPermanent: boolean;
  processor: SettingsProcessor;
}) {
  const { t } = useTranslation("settings");

  return (
    <div className="grid gap-3">
      <SettingCard title={t("compare_title")} description={t("compare_description")}>
        <span className="inline-flex h-8 items-center rounded-lg bg-secondary px-2.5 text-sm font-medium text-secondary-foreground">
          {t("compare_time_size")}
        </span>
      </SettingCard>

      <SettingCard title={t("deletion_title")} description={t("deletion_description")} stacked>
        <Choices
          name="deletion"
          label={t("deletion_title")}
          value={settings.deletion}
          options={DELETION_MODES.map((mode) => ({
            value: mode,
            title: t(DELETION_KEYS[mode].title),
            hint: t(DELETION_KEYS[mode].hint),
          }))}
          onChange={(mode) => void processor.changeDeletion(mode)}
        />
      </SettingCard>

      {/* The naming is of no use without the versions folder: shown only with it, sliding in */}
      {settings.deletion === "versioning" && (
        <div className="animate-in duration-200 fade-in slide-in-from-top-2">
          <SettingCard title={t("naming_title")} description={t("naming_description")} stacked>
            <Choices
              name="naming"
              label={t("naming_title")}
              value={settings.versionNaming}
              options={VERSION_NAMINGS.map((naming) => ({
                value: naming,
                title: t(NAMING_KEYS[naming].title),
                hint: t(NAMING_KEYS[naming].hint),
              }))}
              onChange={(versionNaming) => void processor.change({ versionNaming })}
            />
          </SettingCard>
        </div>
      )}

      <PermanentDialog
        open={confirmingPermanent}
        onConfirm={() => void processor.confirmPermanent()}
        onClose={() => processor.cancelPermanent()}
      />
    </div>
  );
}

/** A choice of one: each option with its hint under it. */
function Choices<T extends string>({
  name,
  label,
  value,
  options,
  onChange,
}: {
  name: string;
  label: string;
  value: T;
  options: { value: T; title: string; hint: string }[];
  onChange: (value: T) => void;
}) {
  return (
    <RadioGroup value={value} aria-label={label} onValueChange={(next) => onChange(next as T)}>
      {options.map((option) => {
        const id = `${name}-${option.value}`;
        return (
          <div key={option.value} className="flex items-start gap-3">
            <RadioGroupItem id={id} value={option.value} className="mt-0.5" />
            <Label htmlFor={id} className="grid gap-1 font-normal">
              <span className="text-sm">{option.title}</span>
              <span className="text-sm text-muted-foreground">{option.hint}</span>
            </Label>
          </div>
        );
      })}
    </RadioGroup>
  );
}
