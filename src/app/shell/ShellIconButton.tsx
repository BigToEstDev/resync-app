import type { ComponentProps } from "react";
import type { LucideIcon } from "lucide-react";

import { Button } from "@/components/ui/button";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";

/**
 * An icon button of the frame with its label as the accessible name and the tooltip. Passes the rest of
 * the props to the button, so it can be a trigger (`asChild` of a menu).
 */
export function ShellIconButton({
  icon: Icon,
  label,
  ...props
}: { icon: LucideIcon; label: string } & Omit<ComponentProps<typeof Button>, "children">) {
  return (
    <Tooltip>
      <TooltipTrigger asChild>
        <Button variant="ghost" size="icon-sm" aria-label={label} {...props}>
          <Icon />
        </Button>
      </TooltipTrigger>
      <TooltipContent>{label}</TooltipContent>
    </Tooltip>
  );
}
