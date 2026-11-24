import type { DeletionMode } from "@/core/sync/Deletion";

import type { Profile } from "../domain/Profile";
import type { ProfileRepository } from "../domain/ProfileRepository";
import { profileCommand as call } from "./profileCommand";

/** The profiles in the app's data folder, through the commands of `src-tauri/src/commands`. */
export class TauriProfileRepository implements ProfileRepository {
  list(presetId: string): Promise<Profile[]> {
    return call("profiles_list", { presetId });
  }

  reorder(presetId: string, ids: string[]): Promise<void> {
    return call("profiles_reorder", { presetId, ids });
  }

  create(presetId: string, name: string): Promise<Profile> {
    return call("profile_create", { presetId, name });
  }

  rename(id: string, name: string): Promise<Profile> {
    return call("profile_rename", { id, name });
  }

  delete(id: string): Promise<void> {
    return call("profile_delete", { id });
  }

  async getActive(presetId: string): Promise<string | null> {
    const preset = await call<{ activeProfile: string | null }>("preset_get", { id: presetId });
    return preset.activeProfile;
  }

  setActive(presetId: string, id: string | null): Promise<void> {
    return call("profiles_set_active", { presetId, id });
  }

  setDeletionOfAll(deletion: DeletionMode): Promise<void> {
    return call("profiles_set_deletion", { deletion });
  }
}
