import { DEFAULT_SETTINGS, type AppSettings } from "../../domain/AppSettings";

/** The sections of the dialog, in the order of the list on its left. */
export const SETTINGS_SECTIONS = ["appearance", "sync", "presets"] as const;

export type SettingsSection = (typeof SETTINGS_SECTIONS)[number];

export interface SettingsState {
  status: "loading" | "ready" | "failed";
  settings: AppSettings;
  section: SettingsSection;
  /** The last change was not saved and was taken back. */
  saveFailed: boolean;
  /** «Delete for good» is asked for: the confirmation is open. */
  confirmingPermanent: boolean;
}

export const initialSettingsState: SettingsState = {
  status: "loading",
  settings: DEFAULT_SETTINGS,
  section: "appearance",
  saveFailed: false,
  confirmingPermanent: false,
};
