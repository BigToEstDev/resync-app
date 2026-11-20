import { createRootRouteWithContext, Outlet } from "@tanstack/react-router";

import type { AppContainer } from "@/app/container";
import { AppShell } from "@/app/shell/AppShell";

/**
 * What every route gets in `beforeLoad` and loaders: the same container the screens get through React
 * context.
 */
export interface RouterContext {
  container: AppContainer;
}

export const Route = createRootRouteWithContext<RouterContext>()({
  component: Root,
});

function Root() {
  return (
    <AppShell>
      <Outlet />
    </AppShell>
  );
}
