import { LoaderCircle } from "lucide-react";
import { useTranslation } from "react-i18next";

import { Button } from "@/components/ui/button";
import { Label } from "@/components/ui/label";
import { RadioGroup, RadioGroupItem } from "@/components/ui/radio-group";
import { Switch } from "@/components/ui/switch";
import { cn } from "@/lib/utils";
import {
  DELETION_MODES,
  VERSION_NAMINGS,
  type DeletionMode,
  type VersionNaming,
} from "@/core/sync/Deletion";

import { ConfirmDialog } from "@/components/ui/confirm-dialog";
import { SettingCard } from "./SettingCard";
import type { SettingsProcessor } from "./SettingsProcessor";
import type { ApplyStatus, SettingsState } from "./SettingsState";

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
 * plan/steps/arc/step_4.md, П 1); whether a sync deleting much of a side asks first; where the deleted and the replaced files go - for new profiles, or for
 * all of them at once - and how the versions are named.
 */
export function SyncSection({
  state,
  processor,
}: {
  state: SettingsState;
  processor: SettingsProcessor;
}) {
  const { t } = useTranslation("settings");
  const { settings } = state;

  return (
    <div className="grid gap-3">
      <SettingCard title={t("compare_title")} description={t("compare_description")}>
        <span className="inline-flex h-8 items-center rounded-lg bg-secondary px-2.5 text-sm font-medium text-secondary-foreground">
          {t("compare_time_size")}
        </span>
      </SettingCard>

      <SettingCard title={t("mass_deletion_title")} description={t("mass_deletion_description")}>
        <Switch
          aria-label={t("mass_deletion_title")}
          checked={settings.massDeletionWarning}
          onCheckedChange={(massDeletionWarning) => void processor.change({ massDeletionWarning })}
        />
      </SettingCard>

      <SettingCard title={t("deletion_title")} description={t("deletion_description")} stacked>
        <div className="grid gap-4">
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
          <ApplyToAll
            apply={state.apply}
            locked={state.locked}
            onApply={() => processor.askApplyToAll()}
          />
        </div>
      </SettingCard>

      {/* Always shown: a profile may keep its versions whatever the mode of the settings is */}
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

      <ConfirmDialog
        open={state.confirmingPermanent}
        title={t("permanent_title")}
        description={t("permanent_description")}
        onConfirm={() => void processor.confirmPermanent()}
        onClose={() => processor.cancelPermanent()}
      />
      <ConfirmDialog
        open={state.apply.type === "confirming"}
        title={t("apply_all_title")}
        description={t("apply_all_description", {
          mode: t(DELETION_KEYS[settings.deletion].title),
        })}
        onConfirm={() => void processor.confirmApplyToAll()}
        onClose={() => processor.cancelApplyToAll()}
      />
    </div>
  );
}

/** Gives every profile the chosen mode; how it ended - next to it. Waits while a profile is synced. */
function ApplyToAll({
  apply,
  locked,
  onApply,
}: {
  apply: ApplyStatus;
  locked: boolean;
  onApply: () => void;
}) {
  const { t } = useTranslation("settings");
  const applying = apply.type === "applying";
  const result =
    apply.type === "done"
      ? { text: t("apply_all_done"), className: "text-muted-foreground" }
      : apply.type === "failed"
        ? {
            text: t(apply.busy ? "apply_all_busy" : "apply_all_failed"),
            className: "text-destructive",
          }
        : null;

  return (
    // On the right; how it ended - to the left of it
    <div className="flex flex-wrap items-center justify-end gap-3 pt-2">
      {locked ? (
        <span className="text-sm text-muted-foreground">{t("apply_all_busy")}</span>
      ) : (
        result && <span className={cn("text-sm", result.className)}>{result.text}</span>
      )}
      <Button variant="outline" size="sm" disabled={locked || applying} onClick={onApply}>
        {applying && <LoaderCircle className="animate-spin" />}
        {t("apply_all")}
      </Button>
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
