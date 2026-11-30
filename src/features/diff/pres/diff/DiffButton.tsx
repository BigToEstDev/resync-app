import { FolderSync, GitCompareArrows, LoaderCircle, RotateCcw } from "lucide-react";
import { useTranslation } from "react-i18next";

import { Button } from "@/components/ui/button";
import type { ReactNode } from "react";

import { Progress } from "@/components/ui/progress";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";

import { progressPercent } from "../../domain/SyncReport";
import type { DiffProcessor } from "./DiffProcessor";
import type { DiffState } from "./DiffState";

/**
 * The button of the card, in two states: «Show differences», and once they are shown - «Sync», with the
 * differences built anew next to it. With the differences off - «Sync» at once: the scan and the sync in
 * one go. While either works - its progress and the cancel. Two ways - «Compare anew» next to
 * them ([`RefreshButton`]).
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
          {state.checking ? <LoaderCircle className="animate-spin" /> : <FolderSync />}
          <span className="truncate">{t("sync")}</span>
        </Button>
        <ButtonTip title={t("show_differences")} hint={showDiffHint(state, t)}>
          <Button
            variant="outline"
            size="icon"
            aria-label={t("show_differences")}
            disabled={state.blocked}
            onClick={() => void processor.build()}
          >
            <GitCompareArrows />
          </Button>
        </ButtonTip>
        <RefreshButton state={state} processor={processor} />
      </div>
    );
  }

  // The kept diff is asked for: a build now would replace it
  const disabled = state.blocked || status.type === "loading";

  return (
    <div className="flex gap-2">
      {state.showDiff ? (
        <ButtonTip title={null} hint={showDiffHint(state, t)}>
          <Button
            className="min-w-0 flex-1"
            disabled={disabled || state.refreshing}
            onClick={() => void processor.build()}
          >
            <GitCompareArrows />
            <span className="truncate">{t("show_differences")}</span>
          </Button>
        </ButtonTip>
      ) : (
        <Button
          className="min-w-0 flex-1"
          disabled={disabled || state.refreshing}
          onClick={() => void processor.syncDirectly()}
        >
          <FolderSync />
          <span className="truncate">{t("sync")}</span>
        </Button>
      )}
      <RefreshButton state={state} processor={processor} />
    </div>
  );
}

type Translate = ReturnType<typeof useTranslation<"diff">>["t"];

/** Two ways «Show differences» compares with the last sync - said next to «Compare anew». */
function showDiffHint(state: DiffState, t: Translate): string | null {
  return state.twoWay ? t("show_differences_hint_two_way") : null;
}

/**
 * The tooltip of a button: its `title` (none - the button says it) and `hint` - what it does; nothing to
 * say - no tooltip.
 */
function ButtonTip({
  title,
  hint,
  children,
}: {
  title: string | null;
  hint: string | null;
  children: ReactNode;
}) {
  if (title === null && hint === null) return children;
  return (
    <Tooltip>
      <TooltipTrigger asChild>{children}</TooltipTrigger>
      <TooltipContent className="max-w-72">
        {title !== null && <p className={hint !== null ? "font-medium" : ""}>{title}</p>}
        {hint !== null && <p>{hint}</p>}
      </TooltipContent>
    </Tooltip>
  );
}

/**
 * «Compare anew» - two ways only: compared as if the folders were seen the first time; what it
 * does - in the tooltip. None one way.
 */
function RefreshButton({ state, processor }: { state: DiffState; processor: DiffProcessor }) {
  const { t } = useTranslation("diff");
  if (!state.twoWay) return null;
  const { type } = state.status;
  const disabled =
    state.blocked ||
    type === "loading" ||
    (type === "ready" && !processor.isFree()) ||
    state.refreshing;

  return (
    <ButtonTip title={t("refresh_differences")} hint={t("refresh_differences_hint")}>
      <Button
        variant="outline"
        size="icon"
        aria-label={t("refresh_differences")}
        aria-busy={state.refreshing}
        disabled={disabled}
        onClick={() => void processor.refresh()}
      >
        {state.refreshing ? <LoaderCircle className="animate-spin" /> : <RotateCcw />}
      </Button>
    </ButtonTip>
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
