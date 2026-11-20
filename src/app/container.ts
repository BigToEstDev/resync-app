import { ConsoleErrorLog, type ErrorLog } from "@/core/log/ErrorLog";
import { TauriWindowService } from "@/core/window/TauriWindowService";
import type { WindowService } from "@/core/window/WindowService";

/**
 * Everything screens and routes depend on, built once in one place - the composition root. Screens get
 * it through React context (`useAppContainer`), route guards through the router context.
 *
 * A feature adds its repositories here as it gets them. Tests build their own processors with fakes.
 */
export interface AppContainer {
  errorLog: ErrorLog;
  window: WindowService;
}

export function createAppContainer(): AppContainer {
  return {
    errorLog: new ConsoleErrorLog(),
    window: new TauriWindowService(),
  };
}
