import type { LucideIcon } from "lucide-react";

import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";
import { cn } from "@/lib/utils";

/**
 * A round button of the card with its label as the accessible name and the tooltip.
 *
 * - `ring` - a circle in a circle: the direction, the main control between the folders.
 * - `small` - one small circle: the swap at the side.
 */
export function RoundIconButton({
  icon: Icon,
  label,
  look,
  disabled,
  onClick,
  className,
}: {
  icon: LucideIcon;
  label: string;
  look: "ring" | "small";
  disabled: boolean;
  onClick: () => void;
  className?: string;
}) {
  return (
    <Tooltip>
      <TooltipTrigger asChild>
        <button
          type="button"
          aria-label={label}
          disabled={disabled}
          onClick={onClick}
          className={cn(
            "group flex items-center justify-center rounded-full outline-none focus-visible:ring-2 focus-visible:ring-ring/50 disabled:opacity-50",
            look === "ring"
              ? "size-11 border border-border bg-card hover:border-secondary"
              : "size-8 border border-border bg-card text-muted-foreground hover:bg-muted hover:text-foreground",
            className,
          )}
        >
          {look === "ring" ? (
            <span className="flex size-8 items-center justify-center rounded-full bg-secondary text-secondary-foreground transition-transform group-active:scale-95">
              <Icon className="size-4" />
            </span>
          ) : (
            <Icon className="size-3.5" />
          )}
        </button>
      </TooltipTrigger>
      <TooltipContent>{label}</TooltipContent>
    </Tooltip>
  );
}
