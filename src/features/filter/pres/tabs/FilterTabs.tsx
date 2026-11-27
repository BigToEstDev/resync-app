import { useTranslation } from "react-i18next";

import { useAppContainer } from "@/app/AppContainerContext";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import type { PathPicker } from "@/core/dialog/PathPicker";
import { useProcessor } from "@/core/mvi/useProcessor";
import { SettingCard } from "@/features/settings/pres/dialog/SettingCard";

import type { FilterList } from "../../domain/FilterList";
import { RULE_KINDS, type RuleKind } from "../../domain/FilterRules";
import { FilterListView } from "../list/FilterListView";
import { FilterProcessor, type RuleSource } from "../list/FilterProcessor";

/** Whose filter it is: the global one of the settings or a profile's - its texts differ. */
export type FilterScope = "global" | "profile";

/**
 * A filter on tabs «Folders / Files / Masks»: a tab is a screen of its own - a card with the list of its
 * kind and its own processor, made when the tab is shown. `createFilter` - the filter each one changes;
 * `onChanged` - a list was saved changed; `inheritedHint` - where the inherited rules are changed.
 */
export function FilterTabs({
  scope,
  createFilter,
  onChanged,
  inheritedHint,
}: {
  scope: FilterScope;
  createFilter: () => FilterList;
  onChanged: () => void;
  inheritedHint?: string;
}) {
  const { t } = useTranslation("filter");
  const tabLabel: Record<RuleKind, string> = {
    folder: t("tab_folders"),
    file: t("tab_files"),
    mask: t("tab_masks"),
  };

  return (
    <Tabs defaultValue={RULE_KINDS[0]}>
      <TabsList className="w-full">
        {RULE_KINDS.map((kind) => (
          <TabsTrigger key={kind} value={kind}>
            {tabLabel[kind]}
          </TabsTrigger>
        ))}
      </TabsList>
      {RULE_KINDS.map((kind) => (
        <TabsContent key={kind} value={kind}>
          <FilterKindCard
            kind={kind}
            scope={scope}
            createFilter={createFilter}
            onChanged={onChanged}
            inheritedHint={inheritedHint}
          />
        </TabsContent>
      ))}
    </Tabs>
  );
}

function FilterKindCard({
  kind,
  scope,
  createFilter,
  onChanged,
  inheritedHint,
}: {
  kind: RuleKind;
  scope: FilterScope;
  createFilter: () => FilterList;
  onChanged: () => void;
  inheritedHint?: string;
}) {
  const { t } = useTranslation("filter");
  const { folderPicker, filePicker, errorLog } = useAppContainer();
  const [state, processor] = useProcessor(
    () =>
      new FilterProcessor(
        createFilter(),
        kind,
        ruleSource(kind, folderPicker, filePicker),
        errorLog,
      ),
    (effect) => {
      if (effect.type === "changed") onChanged();
    },
  );

  const texts = {
    folder: {
      title: t("folders_title"),
      description:
        scope === "global" ? t("global_folders_description") : t("profile_folders_description"),
      empty: t("empty_folders"),
    },
    file: {
      title: t("files_title"),
      description:
        scope === "global" ? t("global_files_description") : t("profile_files_description"),
      empty: t("empty_files"),
    },
    mask: {
      title: t("masks_title"),
      description:
        scope === "global" ? t("global_masks_description") : t("profile_masks_description"),
      empty: t("empty_masks"),
    },
  }[kind];

  return (
    <SettingCard title={texts.title} description={texts.description} stacked>
      <FilterListView
        kind={kind}
        state={state}
        processor={processor}
        emptyText={texts.empty}
        inheritedHint={inheritedHint}
      />
    </SettingCard>
  );
}

/** Where a rule of `kind` comes from: a folder or a file - from its dialog, a mask - typed. */
function ruleSource(kind: RuleKind, folderPicker: PathPicker, filePicker: PathPicker): RuleSource {
  switch (kind) {
    case "folder":
      return { type: "picker", picker: folderPicker };
    case "file":
      return { type: "picker", picker: filePicker };
    case "mask":
      return { type: "typed" };
  }
}
