import type { ReactNode } from "react";
import { useTranslation } from "react-i18next";

import { useAppContainer } from "@/app/AppContainerContext";
import { useProcessor } from "@/core/mvi/useProcessor";

import { NameDialog } from "../shared/NameDialog";
import { TabsLayout } from "../shared/TabsLayout";
import { PresetsProcessor } from "./PresetsProcessor";
import { PresetSwitcher } from "./PresetSwitcher";

/**
 * The presets: what the active one shows - `children`, given its id and the `switcher` chip to put first
 * in the row of its tabs. While there is no active preset yet (loading, or failed) - the row with the
 * chip alone, and `empty` under it.
 */
export function PresetsScreen({
  empty,
  children,
}: {
  empty: ReactNode;
  children: (presetId: string, switcher: ReactNode) => ReactNode;
}) {
  const { t } = useTranslation(["profiles", "common"]);
  const { presets, presetChanges, syncActivity, errorLog } = useAppContainer();
  const [state, processor] = useProcessor(
    () => new PresetsProcessor(presets, presetChanges, syncActivity, errorLog),
  );
  const switcher = <PresetSwitcher state={state} processor={processor} />;

  return (
    <>
      {state.activeId ? (
        children(state.activeId, switcher)
      ) : (
        <TabsLayout bar={switcher}>{empty}</TabsLayout>
      )}

      <NameDialog
        dialog={state.create}
        subject="preset"
        title={t("new_preset")}
        placeholder={t("preset_name_placeholder")}
        submitLabel={t("common:action_create")}
        onNameChange={(name) => processor.changeName(name)}
        onSubmit={() => void processor.submitCreate()}
        onClose={() => processor.closeCreate()}
      />
    </>
  );
}
