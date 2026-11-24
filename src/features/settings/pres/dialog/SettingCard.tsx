import type { ReactNode } from "react";

import { cn } from "@/lib/utils";

/**
 * One setting: its title and what it does, and the control - on the right, or under them when `stacked`
 * (a list of choices with their hints).
 */
export function SettingCard({
  title,
  description,
  stacked = false,
  children,
}: {
  title: string;
  description: string;
  stacked?: boolean;
  children: ReactNode;
}) {
  return (
    <div
      className={cn(
        "flex gap-4 rounded-(--radius-section) border border-border p-4",
        stacked ? "flex-col" : "items-center justify-between",
      )}
    >
      <div className="grid min-w-0 gap-1">
        <h3 className="text-sm font-medium">{title}</h3>
        <p className="text-sm text-muted-foreground">{description}</p>
      </div>
      <div className="shrink-0">{children}</div>
    </div>
  );
}
