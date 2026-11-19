import { createContext, useContext, type ReactNode } from "react";

import type { AppContainer } from "@/app/container";

const AppContainerContext = createContext<AppContainer | null>(null);

export function AppContainerProvider({
  container,
  children,
}: {
  container: AppContainer;
  children: ReactNode;
}) {
  return <AppContainerContext.Provider value={container}>{children}</AppContainerContext.Provider>;
}

export function useAppContainer(): AppContainer {
  const container = useContext(AppContainerContext);
  if (container === null) {
    throw new Error("useAppContainer must be used within AppContainerProvider");
  }
  return container;
}
