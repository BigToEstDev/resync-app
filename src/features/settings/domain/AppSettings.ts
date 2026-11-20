import type { LanguageChoice } from "@/core/i18n/i18n";
import { DEFAULT_THEME_MODE, type ThemeMode } from "@/core/theme/theme";

/** The settings of the app as the UI uses them. */
export interface AppSettings {
  theme: ThemeMode;
  language: LanguageChoice;
}

/** The same defaults as the core's (`settings::Settings`): dark, the system's language. */
export const DEFAULT_SETTINGS: AppSettings = { theme: DEFAULT_THEME_MODE, language: "system" };
