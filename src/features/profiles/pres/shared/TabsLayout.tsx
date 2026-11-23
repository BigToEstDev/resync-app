import type { ReactNode } from "react";

import { Section } from "@/components/shell/Section";

/** The row of the preset and its tabs (section 2) - `bar`, and under it what the active tab shows. */
export function TabsLayout({ bar, children }: { bar: ReactNode; children: ReactNode }) {
  return (
    <div className="flex h-full flex-col gap-shell">
      <Section className="flex h-9 shrink-0 items-center gap-1 rounded-(--radius-section-top) p-1">
        {bar}
      </Section>
      <div className="min-h-0 flex-1">{children}</div>
    </div>
  );
}
