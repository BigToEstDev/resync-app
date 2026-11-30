import { invoke } from "@tauri-apps/api/core";

import type { LanguageChoice } from "@/core/i18n/i18n";
import { LANGUAGES, type Language } from "@/core/i18n/resources";

import type { AppSettings } from "../domain/AppSettings";
import type { SettingsRepository } from "../domain/SettingsRepository";

/** The settings as the core keeps them: no language - the system's. */
interface SettingsDto {
  theme: AppSettings["theme"];
  language: string | null;
  deletion: AppSettings["deletion"];
  versionNaming: AppSettings["versionNaming"];
  massDeletionWarning: boolean;
}

// A language the app no longer has (a file of another version) - the system's
function toLanguage(code: string | null): LanguageChoice {
  return code !== null && LANGUAGES.includes(code as Language) ? (code as Language) : "system";
}

function toDomain(dto: SettingsDto): AppSettings {
  return { ...dto, language: toLanguage(dto.language) };
}

function toDto(settings: AppSettings): SettingsDto {
  return { ...settings, language: settings.language === "system" ? null : settings.language };
}

/** `settings.json` of the app's data folder, through `settings_get` / `settings_update`. */
export class TauriSettingsRepository implements SettingsRepository {
  async get(): Promise<AppSettings> {
    return toDomain(await invoke<SettingsDto>("settings_get"));
  }

  async update(settings: AppSettings): Promise<AppSettings> {
    return toDomain(await invoke<SettingsDto>("settings_update", { settings: toDto(settings) }));
  }
}
