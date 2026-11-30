import { FolderSync, FolderX, Info, Layers, Palette, type LucideIcon } from "lucide-react";
import { useTranslation } from "react-i18next";

import { useAppContainer } from "@/app/AppContainerContext";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogTitle } from "@/components/ui/dialog";
import { ScrollArea } from "@/components/ui/scroll-area";
import { Skeleton } from "@/components/ui/skeleton";
import { useProcessor } from "@/core/mvi/useProcessor";
import { AboutSection } from "@/features/about/pres/AboutSection";
import { GlobalFilterSection } from "@/features/filter/pres/global/GlobalFilterSection";
import { PresetsSettingsSection } from "@/features/profiles/pres/settings/PresetsSettingsSection";
import { cn } from "@/lib/utils";

import { applySettings } from "../applySettings";
import { AppearanceSection } from "./AppearanceSection";
import { SETTINGS_DIALOG } from "./layout";
import { SettingsProcessor } from "./SettingsProcessor";
import { SETTINGS_SECTIONS, type SettingsSection, type SettingsState } from "./SettingsState";
import { SyncSection } from "./SyncSection";

const SECTION_ICONS: Record<SettingsSection, LucideIcon> = {
  appearance: Palette,
  sync: FolderSync,
  filter: FolderX,
  presets: Layers,
  about: Info,
};

/**
 * The settings: the sections on the left, the chosen one on the right. The content - and its processor -
 * exists only while the dialog is open, so it reads the settings anew each time.
 */
export function SettingsDialog({
  open,
  onOpenChange,
}: {
  open: boolean;
  onOpenChange: (open: boolean) => void;
}) {
  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent
        className="flex max-h-[calc(100%-2rem)] gap-0 overflow-hidden p-0 sm:max-w-[calc(100%-2rem)]"
        style={{ width: SETTINGS_DIALOG.widthPx, height: SETTINGS_DIALOG.heightPx }}
      >
        <SettingsPanel />
      </DialogContent>
    </Dialog>
  );
}

function SettingsPanel() {
  const { t } = useTranslation(["settings", "common"]);
  const { settings, profiles, profileChanges, syncActivity, errorLog } = useAppContainer();
  const [state, processor] = useProcessor(
    () =>
      new SettingsProcessor(
        settings,
        applySettings,
        profiles,
        profileChanges,
        syncActivity,
        errorLog,
      ),
  );

  return (
    <>
      <nav
        className="flex shrink-0 flex-col gap-1 border-r border-border bg-card p-3"
        style={{ width: SETTINGS_DIALOG.navWidthPx }}
      >
        <DialogTitle className="px-2 pb-2 text-base">{t("title")}</DialogTitle>
        {SETTINGS_SECTIONS.map((section) => {
          const Icon = SECTION_ICONS[section];
          const chosen = section === state.section;
          return (
            <button
              key={section}
              type="button"
              aria-current={chosen ? "page" : undefined}
              onClick={() => processor.openSection(section)}
              className={cn(
                "flex h-9 items-center gap-2 rounded-lg px-2 text-left text-sm outline-none focus-visible:ring-2 focus-visible:ring-ring/50",
                chosen
                  ? "bg-secondary text-secondary-foreground"
                  : "text-muted-foreground hover:bg-muted hover:text-foreground",
              )}
            >
              <Icon className="size-4 shrink-0" />
              {t(`section_${section}`)}
            </button>
          );
        })}
      </nav>

      <ScrollArea className="min-w-0 flex-1">
        <div className="flex flex-col gap-4 p-6">
          <h2 className="text-lg font-medium">{t(`section_${state.section}`)}</h2>
          <DialogDescription className="sr-only">{t("description")}</DialogDescription>
          <SectionContent state={state} processor={processor} />
        </div>
      </ScrollArea>
    </>
  );
}

function SectionContent({
  state,
  processor,
}: {
  state: SettingsState;
  processor: SettingsProcessor;
}) {
  const { t } = useTranslation(["settings", "common"]);

  // The presets, the filter and "About" are kept apart from the settings, with their own processors
  if (state.section === "presets") return <PresetsSettingsSection />;
  if (state.section === "about") return <AboutSection />;
  if (state.section === "filter") return <GlobalFilterSection />;

  if (state.status === "loading") {
    return (
      <div className="grid gap-3" aria-busy>
        <Skeleton className="h-20 w-full rounded-(--radius-section)" />
        <Skeleton className="h-20 w-full rounded-(--radius-section)" />
      </div>
    );
  }

  if (state.status === "failed") {
    return (
      <div className="flex flex-col items-start gap-2 text-sm text-destructive">
        {t("load_failed")}
        <Button variant="ghost" size="sm" onClick={() => void processor.load()}>
          {t("common:action_retry")}
        </Button>
      </div>
    );
  }

  return (
    <>
      {state.section === "sync" ? (
        <SyncSection state={state} processor={processor} />
      ) : (
        <AppearanceSection
          settings={state.settings}
          onChange={(patch) => void processor.change(patch)}
        />
      )}
      {state.saveFailed && <p className="text-sm text-destructive">{t("save_failed")}</p>}
    </>
  );
}
