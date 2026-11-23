import type { Preset } from "../domain/Preset";
import type { PresetRepository } from "../domain/PresetRepository";
import { profileCommand as call } from "./profileCommand";

/** The presets in the app's data folder, through the commands of `src-tauri/src/commands`. */
export class TauriPresetRepository implements PresetRepository {
  list(): Promise<Preset[]> {
    return call("presets_list");
  }

  create(name: string): Promise<Preset> {
    return call("preset_create", { name });
  }

  rename(id: string, name: string): Promise<Preset> {
    return call("preset_rename", { id, name });
  }

  delete(id: string): Promise<void> {
    return call("preset_delete", { id });
  }

  async getActive(): Promise<string | null> {
    const session = await call<{ activePreset: string | null }>("session_get");
    return session.activePreset;
  }

  setActive(id: string): Promise<void> {
    return call("session_set_active_preset", { id });
  }
}
