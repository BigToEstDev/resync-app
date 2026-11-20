import type { ReactNode } from "react";

import { TooltipProvider } from "@/components/ui/tooltip";

import { SyncTabs } from "./SyncTabs";
import { TitleBar } from "./TitleBar";

/** The frame of the window: the title bar, the tabs of the open syncs, and the page of a route under them. */
export function AppShell({ children }: { children: ReactNode }) {
  return (
    <TooltipProvider>
      <div className="flex h-screen flex-col overflow-hidden bg-background">
        <TitleBar />
        <div className="flex min-h-0 flex-1 flex-col gap-shell px-shell pb-shell">
          <SyncTabs />
          <main className="min-h-0 flex-1">{children}</main>
        </div>
      </div>
    </TooltipProvider>
  );
}
