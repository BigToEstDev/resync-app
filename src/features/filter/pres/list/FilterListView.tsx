import { LoaderCircle, Plus, Trash2 } from "lucide-react";
import { useTranslation } from "react-i18next";

import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { ScrollArea } from "@/components/ui/scroll-area";
import { Skeleton } from "@/components/ui/skeleton";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";
import { useDelayedFlag } from "@/hooks/useDelayedFlag";

import type { RuleKind } from "../../domain/FilterRules";
import { filterFailureText } from "./filterFailureText";
import type { FilterProcessor } from "./FilterProcessor";
import type { FilterState } from "./FilterState";

/** A change quicker than this shows no busy look: the buttons do not blink. */
const BUSY_LOOK_DELAY_MS = 300;

/**
 * The rules scroll past about 8 rows. On the viewport, not on the area: an area of no height of its own
 * grows with its content and never scrolls.
 */
const SCROLL_HEIGHT = "max-h-80";

/**
 * One list of a filter - the rules of `kind` - like the PATH of Windows: a row per rule with «Delete»; when
 * empty - `emptyText`. The inherited rules - under it, only to read, with where to change them
 * (`inheritedHint`). Past a height they scroll; «Add» with the reason of a refusal - under them, always
 * in sight: a mask is typed by it (Enter adds too), a folder or a file - chosen in its dialog.
 * `disabled` - nothing may change now.
 */
export function FilterListView({
  kind,
  state,
  processor,
  emptyText,
  inheritedHint,
  disabled = false,
}: {
  kind: RuleKind;
  state: FilterState;
  processor: FilterProcessor;
  emptyText: string;
  inheritedHint?: string;
  disabled?: boolean;
}) {
  const { t } = useTranslation(["filter", "card", "common"]);
  const busyLook = useDelayedFlag(state.adding || state.removing !== null, BUSY_LOOK_DELAY_MS);

  if (state.status === "loading") {
    return (
      <div className="grid gap-2" aria-busy>
        <Skeleton className="h-9 w-full rounded-lg" />
        <Skeleton className="h-9 w-full rounded-lg" />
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

  const locked = disabled || busyLook;
  const typed = kind === "mask";

  return (
    <div className="grid grid-cols-1 gap-3">
      <ScrollArea viewportClassName={SCROLL_HEIGHT}>
        <div className="grid grid-cols-1 gap-3">
          <ul className="grid grid-cols-1 gap-1 rounded-lg border border-border p-1">
            {state.items.length === 0 && (
              <li className="px-2 py-2 text-sm text-muted-foreground">{emptyText}</li>
            )}
            {state.items.map((folder) => (
              <li
                key={folder}
                className="flex min-h-9 min-w-0 items-center gap-2 rounded-md pl-2 hover:bg-muted"
              >
                <span className="min-w-0 flex-1 truncate text-sm" title={folder}>
                  {folder}
                </span>
                <Tooltip>
                  <TooltipTrigger asChild>
                    <Button
                      variant="ghost"
                      size="icon-sm"
                      aria-label={t("common:action_delete")}
                      disabled={locked}
                      onClick={() => void processor.remove(folder)}
                    >
                      {state.removing === folder && busyLook ? (
                        <LoaderCircle className="animate-spin" />
                      ) : (
                        <Trash2 />
                      )}
                    </Button>
                  </TooltipTrigger>
                  <TooltipContent>{t("common:action_delete")}</TooltipContent>
                </Tooltip>
              </li>
            ))}
          </ul>

          {state.inherited.length > 0 && (
            <div className="grid grid-cols-1 gap-1">
              <span className="text-xs tracking-widest text-muted-foreground uppercase">
                {t("inherited_title")}
              </span>
              <ul className="grid grid-cols-1 gap-1">
                {state.inherited.map((folder) => (
                  <li
                    key={folder}
                    className="min-w-0 truncate px-2 text-sm text-muted-foreground"
                    title={folder}
                  >
                    {folder}
                  </li>
                ))}
              </ul>
              {inheritedHint && (
                <p className="px-2 text-xs text-muted-foreground">{inheritedHint}</p>
              )}
            </div>
          )}
        </div>
      </ScrollArea>

      <div className="flex flex-wrap items-center justify-between gap-3">
        {typed && (
          <Input
            className="min-w-40 flex-1"
            value={state.draft}
            placeholder={t("mask_placeholder")}
            aria-label={t("mask_label")}
            aria-invalid={state.error !== null}
            disabled={locked}
            onChange={(event) => processor.setDraft(event.target.value)}
            onKeyDown={(event) => {
              if (event.key === "Enter") void processor.add();
            }}
          />
        )}
        {!typed && (
          <p className="min-w-0 text-sm text-destructive">
            {state.error && filterFailureText(t, state.error)}
          </p>
        )}
        <Button
          variant="outline"
          size="sm"
          disabled={locked || (typed && state.draft.trim() === "")}
          onClick={() => void processor.add()}
        >
          {state.adding && busyLook ? <LoaderCircle className="animate-spin" /> : <Plus />}
          {t("common:action_add")}
        </Button>
      </div>
      {typed && state.error && (
        <p className="min-w-0 text-sm text-destructive">{filterFailureText(t, state.error)}</p>
      )}
    </div>
  );
}
