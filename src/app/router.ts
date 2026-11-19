import { createMemoryHistory, createRouter } from "@tanstack/react-router";

import type { AppContainer } from "@/app/container";
import { routeTree } from "@/routeTree.gen";

/** Memory history: a desktop window has no address bar to keep in sync; a reload starts from the start. */
export function createAppRouter(container: AppContainer) {
  return createRouter({
    routeTree,
    history: createMemoryHistory({ initialEntries: ["/"] }),
    context: { container },
  });
}

declare module "@tanstack/react-router" {
  interface Register {
    router: ReturnType<typeof createAppRouter>;
  }
}
