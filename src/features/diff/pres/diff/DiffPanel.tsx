import type { ItemInstance } from "@headless-tree/core";
import { Info } from "lucide-react";
import type { CSSProperties } from "react";
import { useTranslation } from "react-i18next";

import { Button } from "@/components/ui/button";
import { Label } from "@/components/ui/label";
import { Skeleton } from "@/components/ui/skeleton";
import { Switch } from "@/components/ui/switch";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";
import { cn } from "@/lib/utils";

import { hasChanges, type DiffNode } from "../../domain/DiffNode";
import type { SyncReport } from "../../domain/SyncReport";
import { ChangeCountsView } from "./ChangeCountsView";
import type { DiffProcessor } from "./DiffProcessor";
import type { DiffState } from "./DiffState";
import { DiffTreeView } from "./DiffTreeView";
import { failureText } from "./failureText";
import { OneWayRow } from "./OneWayRow";
import type { RowProps } from "./RowFrame";
import { SyncDialogs } from "./SyncDialogs";
import { TwoWayRow } from "./TwoWayRow";

/** The skeleton rows while the folders are scanned. */
const SKELETON_ROWS = 6;

/**
 * The tree of differences (section 1): what the checkboxes mean (a hint) and the title, what changes in all
 * and «show all», below - the tree,
 * or where the diff is: none yet, being built, failed, nothing differs, how the last sync ended. The tree
 * stays while it is synced, its checkboxes wait.
 */
export function DiffPanel({ state, processor }: { state: DiffState; processor: DiffProcessor }) {
  const { t } = useTranslation(["diff", "shell"]);
  const { status } = state;

  return (
    <div className="flex h-full flex-col gap-3">
      <header className="flex items-center gap-3">
        <ChecksHint />
        <h2 className="-ml-1.5 text-sm text-muted-foreground">{t("shell:tree_title")}</h2>
        {(status.type === "ready" || status.type === "syncing") && status.root && (
          <ChangeCountsView
            counts={state.included[status.root.id] ?? status.root.included}
            direction={state.direction}
          />
        )}
        <div className="ml-auto flex items-center gap-2">
          <Switch
            id="diff-show-all"
            size="sm"
            checked={state.showAll}
            onCheckedChange={() => processor.toggleShowAll()}
          />
          <Label htmlFor="diff-show-all" className="text-sm font-normal text-muted-foreground">
            {t("show_all")}
          </Label>
        </div>
      </header>
      <Body state={state} processor={processor} />
      <SyncDialogs dialog={state.dialog} processor={processor} />
    </div>
  );
}

/** What a checkbox of the tree means - on hover or focus. */
function ChecksHint() {
  const { t } = useTranslation("diff");
  const hint = t("checks_hint");

  return (
    <Tooltip>
      <TooltipTrigger asChild>
        <span
          tabIndex={0}
          aria-label={hint}
          className="flex rounded-full text-muted-foreground outline-none focus-visible:ring-2 focus-visible:ring-ring/50"
        >
          <Info className="size-3.5" />
        </span>
      </TooltipTrigger>
      <TooltipContent>{hint}</TooltipContent>
    </Tooltip>
  );
}

function Body({ state, processor }: { state: DiffState; processor: DiffProcessor }) {
  const { t } = useTranslation(["diff", "card", "common", "shell"]);
  const { status } = state;

  switch (status.type) {
    case "idle":
      return state.lastSync ? (
        <SyncSummary report={state.lastSync} onShowFailures={() => processor.showFailures()} />
      ) : (
        <Message>{t("shell:tree_empty")}</Message>
      );
    case "loading":
    case "building":
      return (
        <div className="grid gap-2" aria-busy>
          {Array.from({ length: SKELETON_ROWS }, (_, i) => (
            <Skeleton key={i} className="h-5 w-full" />
          ))}
        </div>
      );
    case "failed":
      return (
        <Message className="text-destructive">{failureText(t, status.kind, status.path)}</Message>
      );
    case "syncing":
      // Synced without showing the differences: the progress is on the button
      if (!status.root) return <Message>{t("syncing_no_diff")}</Message>;
      return <Tree state={state} root={status.root} run={status.run} processor={processor} />;
    case "ready":
      return <Tree state={state} root={status.root} run={status.run} processor={processor} />;
  }
}

/** The tree of a shown diff, its rows by the way it goes; its checkboxes and menus wait while it is synced. */
function Tree({
  state,
  root,
  run,
  processor,
}: {
  state: DiffState;
  root: DiffNode;
  run: number;
  processor: DiffProcessor;
}) {
  const { t } = useTranslation("diff");
  // Nothing to show: no changes, and the unchanged hidden or none at all
  if (!hasChanges(root.changes) && (!state.showAll || !root.hasChildren)) {
    return <Message>{t("no_differences")}</Message>;
  }
  const ready = state.status.type === "ready";
  const editable =
    ready &&
    !state.toggling &&
    !state.checking &&
    state.resolving === null &&
    state.addingToFilter === null;

  const renderRow = (item: ItemInstance<DiffNode>, style: CSSProperties) => {
    const id = Number(item.getId());
    const props: RowProps = {
      item,
      style,
      checkable: ready && state.resolving === null,
      included: state.included[id] ?? item.getItemData().included,
      editable,
      adding: state.addingToFilter === id,
      onAddToFilter: () => void processor.addToFilter(id),
    };
    return state.direction === "twoWay" ? (
      <TwoWayRow
        {...props}
        resolving={state.resolving === id}
        onResolve={(winner) => void processor.resolve(id, winner)}
      />
    ) : (
      <OneWayRow {...props} />
    );
  };

  return (
    <DiffTreeView
      key={run}
      root={root}
      run={run}
      showAll={state.showAll}
      checks={state.checks}
      reload={state.reload}
      processor={processor}
      renderRow={renderRow}
    />
  );
}

/** How the last sync ended: done, stopped; the failures - in a dialog. */
function SyncSummary({
  report,
  onShowFailures,
}: {
  report: SyncReport;
  onShowFailures: () => void;
}) {
  const { t } = useTranslation("diff");
  const failed = report.failures.length;

  return (
    <div className="m-auto flex max-w-md flex-col items-center gap-2 text-center text-sm">
      <p className="text-muted-foreground">
        {t(report.cancelled ? "sync_cancelled" : "sync_done", { count: report.done })}
      </p>
      {failed > 0 && (
        <p className="flex items-center gap-2 text-destructive">
          {t("sync_failed_count", { count: failed })}
          <Button variant="outline" size="sm" onClick={onShowFailures}>
            {t("sync_failures_show")}
          </Button>
        </p>
      )}
    </div>
  );
}

function Message({ children, className }: { children: string; className?: string }) {
  return (
    <p className={cn("m-auto max-w-md text-center text-sm text-muted-foreground", className)}>
      {children}
    </p>
  );
}
