import { useTranslation } from "react-i18next";

import { Label } from "@/components/ui/label";
import { Skeleton } from "@/components/ui/skeleton";
import { Switch } from "@/components/ui/switch";
import { cn } from "@/lib/utils";

import { hasChanges } from "../../domain/DiffNode";
import { ChangeCountsView } from "./ChangeCountsView";
import type { DiffProcessor } from "./DiffProcessor";
import type { DiffState } from "./DiffState";
import { DiffTreeView } from "./DiffTreeView";
import { failureText } from "./failureText";

/** The skeleton rows while the folders are scanned. */
const SKELETON_ROWS = 6;

/**
 * The tree of differences (section 1): the title with what changes in all and «show all», below - the tree,
 * or where the diff is: none yet, being built, failed, nothing differs.
 */
export function DiffPanel({ state, processor }: { state: DiffState; processor: DiffProcessor }) {
  const { t } = useTranslation(["diff", "shell"]);
  const { status } = state;

  return (
    <div className="flex h-full flex-col gap-3">
      <header className="flex items-center gap-3">
        <h2 className="text-sm text-muted-foreground">{t("shell:tree_title")}</h2>
        {status.type === "ready" && <ChangeCountsView counts={status.root.changes} />}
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
    </div>
  );
}

function Body({ state, processor }: { state: DiffState; processor: DiffProcessor }) {
  const { t } = useTranslation(["diff", "card", "common", "shell"]);
  const { status } = state;

  switch (status.type) {
    case "idle":
      return <Message>{t("shell:tree_empty")}</Message>;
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
    case "ready":
      // Nothing to show: no changes, and the unchanged hidden or none at all
      if (!hasChanges(status.root.changes) && (!state.showAll || !status.root.hasChildren)) {
        return <Message>{t("no_differences")}</Message>;
      }
      return (
        <DiffTreeView
          key={status.run}
          root={status.root}
          run={status.run}
          showAll={state.showAll}
          processor={processor}
        />
      );
  }
}

function Message({ children, className }: { children: string; className?: string }) {
  return (
    <p className={cn("m-auto max-w-md text-center text-sm text-muted-foreground", className)}>
      {children}
    </p>
  );
}
