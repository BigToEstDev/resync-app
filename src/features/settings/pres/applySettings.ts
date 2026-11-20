import type { ErrorLog } from "@/core/log/ErrorLog";
import { setLanguage } from "@/core/i18n/i18n";
import { setThemeMode } from "@/core/theme/theme";

import { DEFAULT_SETTINGS, type AppSettings } from "../domain/AppSettings";
import type { SettingsRepository } from "../domain/SettingsRepository";

/** Puts the settings on the UI: the theme and the language. */
export async function applySettings(settings: AppSettings): Promise<void> {
  setThemeMode(settings.theme);
  await setLanguage(settings.language);
}

/**
 * Before the first render: the saved settings, so the window opens in its theme and language at once.
 * Not read - the defaults; the app starts anyway.
 */
export async function applySavedSettings(
  repository: SettingsRepository,
  errorLog: ErrorLog,
): Promise<void> {
  let settings = DEFAULT_SETTINGS;
  try {
    settings = await repository.get();
  } catch (error) {
    errorLog.unexpected("settings.applySaved", error);
  }
  await applySettings(settings);
}
