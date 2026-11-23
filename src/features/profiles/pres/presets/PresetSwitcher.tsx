import { ChevronDown, Plus } from "lucide-react";
import { useTranslation } from "react-i18next";

import { Button } from "@/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import { Skeleton } from "@/components/ui/skeleton";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";

import { PRESETS_MAX } from "../../domain/Preset";
import type { PresetsProcessor } from "./PresetsProcessor";
import type { PresetsState } from "./PresetsState";

/**
 * The chip of the active preset, first in the row of the tabs: opens the list of the presets to switch
 * to, and "New preset" under it. Disabled while a profile is synced - the tooltip says why.
 */
export function PresetSwitcher({
  state,
  processor,
}: {
  state: PresetsState;
  processor: PresetsProcessor;
}) {
  const { t } = useTranslation(["profiles", "common"]);

  if (state.status === "loading") {
    return <Skeleton className="h-7 w-28 shrink-0 rounded-(--radius-tab)" aria-busy />;
  }

  if (state.status === "failed") {
    return (
      <div className="flex shrink-0 items-center gap-2 px-2 text-sm text-destructive">
        {t("presets_load_failed")}
        <Button variant="ghost" size="sm" onClick={() => void processor.load()}>
          {t("common:action_retry")}
        </Button>
      </div>
    );
  }

  const active = state.presets.find((p) => p.id === state.activeId);
  const limitReached = state.presets.length >= PRESETS_MAX;
  const trigger = (
    <Button
      variant="ghost"
      size="sm"
      disabled={state.locked}
      aria-label={t("preset_switch", { name: active?.name ?? "" })}
      className="max-w-48 shrink-0"
    >
      <span className="truncate">{active?.name}</span>
      <ChevronDown />
    </Button>
  );

  return (
    <>
      {state.locked ? (
        <Tooltip>
          <TooltipTrigger asChild>
            {/* A disabled button gets no pointer events - the tooltip hangs on a wrapper */}
            <span tabIndex={0} className="inline-flex shrink-0">
              {trigger}
            </span>
          </TooltipTrigger>
          <TooltipContent side="bottom">{t("locked_while_sync")}</TooltipContent>
        </Tooltip>
      ) : (
        <DropdownMenu>
          <DropdownMenuTrigger asChild>{trigger}</DropdownMenuTrigger>
          <DropdownMenuContent align="start" className="w-auto max-w-72 min-w-48">
            <DropdownMenuRadioGroup
              value={state.activeId ?? ""}
              onValueChange={(id) => processor.select(id)}
            >
              {state.presets.map((preset) => (
                <DropdownMenuRadioItem key={preset.id} value={preset.id}>
                  <span className="truncate">{preset.name}</span>
                </DropdownMenuRadioItem>
              ))}
            </DropdownMenuRadioGroup>
            <DropdownMenuSeparator />
            <DropdownMenuItem
              disabled={!processor.canCreate()}
              onSelect={() => processor.openCreate()}
            >
              <Plus />
              {limitReached
                ? t("error_preset_limit_reached", { max: PRESETS_MAX })
                : t("new_preset")}
            </DropdownMenuItem>
          </DropdownMenuContent>
        </DropdownMenu>
      )}
      <span aria-hidden className="mx-1 h-5 w-px shrink-0 bg-border" />
    </>
  );
}
