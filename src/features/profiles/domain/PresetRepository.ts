import type { Preset } from "./Preset";

/**
 * The presets and the active one, wherever they are kept. Every method fails with a `ProfileFailure`;
 * all but the reads with `syncBusy` too - not while a profile is synced.
 */
export interface PresetRepository {
  /** Oldest first; never empty - the core keeps at least one. */
  list(): Promise<Preset[]>;
  create(name: string): Promise<Preset>;
  /** A new name, unique as at `create`; only its case may change. */
  rename(id: string, name: string): Promise<Preset>;
  /** The preset with its profiles; `lastPreset` for the only one. */
  delete(id: string): Promise<void>;
  /** The id of the preset active at the last close; may point to a preset deleted since. */
  getActive(): Promise<string | null>;
  setActive(id: string): Promise<void>;
}
