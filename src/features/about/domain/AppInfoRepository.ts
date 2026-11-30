import type { AppInfo } from "./AppInfo";

/** Where the app's own information comes from. Fails only unexpectedly. */
export interface AppInfoRepository {
  get(): Promise<AppInfo>;
}
