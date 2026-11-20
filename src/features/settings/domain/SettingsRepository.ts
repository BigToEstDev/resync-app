import type { AppSettings } from "./AppSettings";

/** Where the settings are kept. Fails only unexpectedly - the core takes any settings. */
export interface SettingsRepository {
  get(): Promise<AppSettings>;
  /** Saves all of them and returns them as saved. */
  update(settings: AppSettings): Promise<AppSettings>;
}
