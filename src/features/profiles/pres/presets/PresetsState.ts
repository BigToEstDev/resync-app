import type { Preset } from "../../domain/Preset";
import type { NameDialogState } from "../shared/NameDialogState";

export interface PresetsState {
  status: "loading" | "ready" | "failed";
  /** Oldest first. */
  presets: Preset[];
  activeId: string | null;
  /** A profile is being synced: the presets do not switch, no preset is created. */
  locked: boolean;
  create: NameDialogState | null;
}

export const initialPresetsState: PresetsState = {
  status: "loading",
  presets: [],
  activeId: null,
  locked: false,
  create: null,
};
