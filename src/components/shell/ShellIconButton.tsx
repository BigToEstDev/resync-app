import type { ComponentProps } from "react";
import type { LucideIcon } from "lucide-react";

import { Button } from "@/components/ui/button";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";

/**
 * An icon button of the frame with its label as the accessible name and the tooltip. Passes the rest of
 * the props to the button, so it can be a trigger (`asChild` of a menu).
 *
 * `hint` replaces the tooltip - why the button is disabled. A disabled button gets no pointer events, so
 * its tooltip hangs on a wrapper. `tooltipSide` - where the tooltip opens (above by default); with no
 * room there it flips to the other side.
 */
export function ShellIconButton({
  icon: Icon,
  label,
  hint,
  tooltipSide,
  disabled,
  ...props
}: {
  icon: LucideIcon;
  label: string;
  hint?: string;
  tooltipSide?: ComponentProps<typeof TooltipContent>["side"];
} & Omit<ComponentProps<typeof Button>, "children">) {
  const button = (
    <Button variant="ghost" size="icon-sm" aria-label={label} disabled={disabled} {...props}>
      <Icon />
    </Button>
  );

  return (
    <Tooltip>
      <TooltipTrigger asChild>
        {disabled ? (
          <span tabIndex={0} className="inline-flex">
            {button}
          </span>
        ) : (
          button
        )}
      </TooltipTrigger>
      <TooltipContent side={tooltipSide}>{hint ?? label}</TooltipContent>
    </Tooltip>
  );
}
