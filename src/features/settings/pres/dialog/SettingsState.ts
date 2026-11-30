import { DEFAULT_SETTINGS, type AppSettings } from "../../domain/AppSettings";

/** The sections of the dialog, in the order of the list on its left. */
export const SETTINGS_SECTIONS = ["appearance", "sync", "filter", "presets", "about"] as const;

export type SettingsSection = (typeof SETTINGS_SECTIONS)[number];

/** Giving every profile the mode of the deleted files: asked, on its way, how it ended. */
export type ApplyStatus =
  | { type: "idle" }
  | { type: "confirming" }
  | { type: "applying" }
  | { type: "done" }
  /** `busy` - a profile was being synced. */
  | { type: "failed"; busy: boolean };

export interface SettingsState {
  status: "loading" | "ready" | "failed";
  settings: AppSettings;
  section: SettingsSection;
  /** The last change was not saved and was taken back. */
  saveFailed: boolean;
  /** «Delete for good» is asked for: the confirmation is open. */
  confirmingPermanent: boolean;
  apply: ApplyStatus;
  /** A profile is being synced: the mode is not given to all of them now. */
  locked: boolean;
}

export const initialSettingsState: SettingsState = {
  status: "loading",
  settings: DEFAULT_SETTINGS,
  section: "appearance",
  saveFailed: false,
  confirmingPermanent: false,
  apply: { type: "idle" },
  locked: false,
};
