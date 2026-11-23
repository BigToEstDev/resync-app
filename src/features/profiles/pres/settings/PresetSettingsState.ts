import type { Preset } from "../../domain/Preset";
import type { DeleteDialogState } from "../shared/DeleteDialog";
import type { NameDialogState } from "../shared/NameDialogState";

/** The dialog of a new name for `preset`; `null` in the state while it is closed. */
export interface RenamePresetState extends NameDialogState {
  preset: Preset;
}

/** The confirmation of deleting `preset`; `null` in the state while it is closed. */
export interface DeletePresetState extends DeleteDialogState {
  preset: Preset;
}

export interface PresetSettingsState {
  status: "loading" | "ready" | "failed";
  /** Oldest first. */
  presets: Preset[];
  /** The preset shown on the main screen. */
  activeId: string | null;
  /** A profile is being synced: no preset is created, renamed or deleted. */
  locked: boolean;
  create: NameDialogState | null;
  rename: RenamePresetState | null;
  remove: DeletePresetState | null;
}

export const initialPresetSettingsState: PresetSettingsState = {
  status: "loading",
  presets: [],
  activeId: null,
  locked: false,
  create: null,
  rename: null,
  remove: null,
};
