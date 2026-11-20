import type { ReactNode } from "react";

import { TooltipProvider } from "@/components/ui/tooltip";

import { TitleBar } from "./TitleBar";

/** The frame of the window: the title bar and the page of a route under it. */
export function AppShell({ children }: { children: ReactNode }) {
  return (
    <TooltipProvider>
      <div className="flex h-screen flex-col overflow-hidden bg-background">
        <TitleBar />
        <main className="min-h-0 flex-1 px-shell pb-shell">{children}</main>
      </div>
    </TooltipProvider>
  );
}
