import type { ComponentProps } from "react";

import { cn } from "@/lib/utils";

/** A rounded section of the window on the lighter background: the tabs, the card, the tree. */
export function Section({ className, ...props }: ComponentProps<"section">) {
  return (
    <section
      className={cn("rounded-(--radius-section) bg-card text-card-foreground", className)}
      {...props}
    />
  );
}
