import type { LanguageChoice } from "@/core/i18n/i18n";
import {
  DEFAULT_DELETION_MODE,
  DEFAULT_VERSION_NAMING,
  type DeletionMode,
  type VersionNaming,
} from "@/core/sync/Deletion";
import { DEFAULT_THEME_MODE, type ThemeMode } from "@/core/theme/theme";

/** The settings of the app as the UI uses them. */
export interface AppSettings {
  theme: ThemeMode;
  language: LanguageChoice;
  /** Where the deleted and the replaced files go - for the profiles that do not choose. */
  deletion: DeletionMode;
  versionNaming: VersionNaming;
}

/**
 * The same defaults as the core's (`settings::Settings`): dark, the system's language, to the trash, a
 * folder for every sync.
 */
export const DEFAULT_SETTINGS: AppSettings = {
  theme: DEFAULT_THEME_MODE,
  language: "system",
  deletion: DEFAULT_DELETION_MODE,
  versionNaming: DEFAULT_VERSION_NAMING,
};
