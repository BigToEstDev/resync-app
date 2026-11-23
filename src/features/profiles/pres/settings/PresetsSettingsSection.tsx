import { Pencil, Plus, Trash2 } from "lucide-react";
import { useTranslation } from "react-i18next";

import { useAppContainer } from "@/app/AppContainerContext";
import { ShellIconButton } from "@/components/shell/ShellIconButton";
import { Button } from "@/components/ui/button";
import { Skeleton } from "@/components/ui/skeleton";
import { useProcessor } from "@/core/mvi/useProcessor";

import { PRESETS_MAX, type Preset } from "../../domain/Preset";
import { DeleteDialog } from "../shared/DeleteDialog";
import { NameDialog } from "../shared/NameDialog";
import { PresetSettingsProcessor } from "./PresetSettingsProcessor";
import type { PresetSettingsState } from "./PresetSettingsState";

/**
 * The presets in the settings: a row for each - its name, the mark of the active one, the pencil and the
 * bin - and "New preset" under them. Exists only while its section is open, so it reads them anew.
 */
export function PresetsSettingsSection() {
  const { t } = useTranslation(["profiles", "common"]);
  const { presets, presetChanges, syncActivity, errorLog } = useAppContainer();
  const [state, processor] = useProcessor(
    () => new PresetSettingsProcessor(presets, presetChanges, syncActivity, errorLog),
  );

  if (state.status === "loading") {
    return (
      <div className="grid gap-2" aria-busy>
        <Skeleton className="h-12 w-full rounded-(--radius-section)" />
        <Skeleton className="h-12 w-full rounded-(--radius-section)" />
      </div>
    );
  }

  if (state.status === "failed") {
    return (
      <div className="flex flex-col items-start gap-2 text-sm text-destructive">
        {t("presets_load_failed")}
        <Button variant="ghost" size="sm" onClick={() => void processor.load()}>
          {t("common:action_retry")}
        </Button>
      </div>
    );
  }

  const limitReached = state.presets.length >= PRESETS_MAX;

  return (
    <div className="grid gap-3">
      <ul className="grid gap-2">
        {state.presets.map((preset) => (
          <PresetRow key={preset.id} preset={preset} state={state} processor={processor} />
        ))}
      </ul>

      <div className="flex items-center gap-3">
        <Button
          variant="outline"
          size="sm"
          disabled={!processor.canCreate()}
          onClick={() => processor.openCreate()}
        >
          <Plus />
          {t("new_preset")}
        </Button>
        {(limitReached || state.locked) && (
          <span className="text-sm text-muted-foreground">
            {state.locked
              ? t("locked_while_sync")
              : t("error_preset_limit_reached", { max: PRESETS_MAX })}
          </span>
        )}
      </div>

      <NameDialog
        dialog={state.create}
        subject="preset"
        title={t("new_preset")}
        placeholder={t("preset_name_placeholder")}
        submitLabel={t("common:action_create")}
        onNameChange={(name) => processor.changeCreateName(name)}
        onSubmit={() => void processor.submitCreate()}
        onClose={() => processor.closeCreate()}
      />
      <NameDialog
        dialog={state.rename}
        subject="preset"
        title={t("rename_preset")}
        placeholder={t("preset_name_placeholder")}
        submitLabel={t("common:action_save")}
        onNameChange={(name) => processor.changeRenameName(name)}
        onSubmit={() => void processor.submitRename()}
        onClose={() => processor.closeRename()}
      />
      <DeleteDialog
        dialog={state.remove}
        subject="preset"
        title={t("delete_preset_title", { name: state.remove?.preset.name ?? "" })}
        description={t("delete_preset_description")}
        onConfirm={() => void processor.confirmDelete()}
        onClose={() => processor.closeDelete()}
      />
    </div>
  );
}

function PresetRow({
  preset,
  state,
  processor,
}: {
  preset: Preset;
  state: PresetSettingsState;
  processor: PresetSettingsProcessor;
}) {
  const { t } = useTranslation("profiles");
  const lockedHint = state.locked ? t("locked_while_sync") : undefined;
  const deleteHint = lockedHint ?? (state.presets.length <= 1 ? t("error_last_preset") : undefined);

  return (
    <li className="flex items-center gap-2 rounded-(--radius-section) border border-border py-2 pr-2 pl-4">
      <span className="min-w-0 truncate text-sm font-medium" title={preset.name}>
        {preset.name}
      </span>
      {preset.id === state.activeId && (
        <span className="shrink-0 rounded-md bg-secondary px-1.5 py-0.5 text-xs text-secondary-foreground">
          {t("preset_current")}
        </span>
      )}
      <span className="flex-1" />
      <ShellIconButton
        icon={Pencil}
        label={t("rename_preset")}
        hint={lockedHint}
        disabled={state.locked}
        onClick={() => processor.openRename(preset)}
      />
      <ShellIconButton
        icon={Trash2}
        label={t("delete_preset")}
        hint={deleteHint}
        disabled={!processor.canDelete()}
        onClick={() => processor.askDelete(preset)}
      />
    </li>
  );
}
