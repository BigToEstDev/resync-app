import { FolderSync, GitCompareArrows, LoaderCircle } from "lucide-react";
import { useTranslation } from "react-i18next";

import { Button } from "@/components/ui/button";
import { Progress } from "@/components/ui/progress";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";

import { progressPercent } from "../../domain/SyncReport";
import type { DiffProcessor } from "./DiffProcessor";
import type { DiffState } from "./DiffState";

/**
 * The button of the card, in two states: «Show differences», and once they are shown - «Sync», with the
 * differences built anew next to it. With the differences off - «Sync» at once: the scan and the sync in
 * one go. While either works - its progress and the cancel.
 */
export function DiffButton({ state, processor }: { state: DiffState; processor: DiffProcessor }) {
  const { t } = useTranslation(["diff", "common"]);
  const { status } = state;

  if (status.type === "building") {
    return (
      <Working
        label={t("scanning", { count: status.scanned })}
        onCancel={() => void processor.reset()}
      />
    );
  }

  if (status.type === "syncing") {
    const { itemsDone, itemsTotal } = status.progress;
    return (
      <div className="grid gap-2">
        <Progress aria-label={t("sync_progress_label")} value={progressPercent(status.progress)} />
        <Working
          label={t("syncing", { done: itemsDone, total: itemsTotal })}
          onCancel={() => void processor.cancelSync()}
        />
      </div>
    );
  }

  if (status.type === "ready") {
    return (
      <div className="flex gap-2">
        <Button
          className="min-w-0 flex-1"
          disabled={!processor.canSync()}
          onClick={() => void processor.sync()}
        >
          <FolderSync />
          <span className="truncate">{t("sync")}</span>
        </Button>
        <Tooltip>
          <TooltipTrigger asChild>
            <Button
              variant="outline"
              size="icon"
              aria-label={t("show_differences")}
              disabled={state.blocked}
              onClick={() => void processor.build()}
            >
              <GitCompareArrows />
            </Button>
          </TooltipTrigger>
          <TooltipContent>{t("show_differences")}</TooltipContent>
        </Tooltip>
      </div>
    );
  }

  // The kept diff is asked for: a build now would replace it
  const disabled = state.blocked || status.type === "loading";

  if (!state.showDiff) {
    return (
      <Button className="w-full" disabled={disabled} onClick={() => void processor.syncDirectly()}>
        <FolderSync />
        {t("sync")}
      </Button>
    );
  }

  return (
    <Button className="w-full" disabled={disabled} onClick={() => void processor.build()}>
      <GitCompareArrows />
      {t("show_differences")}
    </Button>
  );
}

/** A long work going on: the busy button with what it does, and the cancel next to it. */
function Working({ label, onCancel }: { label: string; onCancel: () => void }) {
  const { t } = useTranslation("common");

  return (
    <div className="flex gap-2">
      <Button className="min-w-0 flex-1" disabled aria-busy>
        <LoaderCircle className="animate-spin" />
        <span className="truncate">{label}</span>
      </Button>
      <Button variant="outline" onClick={onCancel}>
        {t("action_cancel")}
      </Button>
    </div>
  );
}
