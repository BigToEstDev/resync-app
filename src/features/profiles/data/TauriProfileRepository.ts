import { invokeCommand, knownKind } from "@/core/tauri/invokeCommand";

import type { Profile } from "../domain/Profile";
import { ProfileFailure, type ProfileFailureKind } from "../domain/ProfileFailure";
import type { ProfileRepository } from "../domain/ProfileRepository";

const KNOWN_KINDS: readonly ProfileFailureKind[] = [
  "emptyName",
  "nameTooLong",
  "duplicateName",
  "limitReached",
  "notFound",
];

function call<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  return invokeCommand<T>(
    command,
    args,
    (error) => new ProfileFailure(knownKind(error, KNOWN_KINDS), error),
  );
}

/** The profiles in the app's data folder, through the commands of `src-tauri/src/commands`. */
export class TauriProfileRepository implements ProfileRepository {
  list(): Promise<Profile[]> {
    return call("profiles_list");
  }

  reorder(ids: string[]): Promise<void> {
    return call("profiles_reorder", { ids });
  }

  create(name: string): Promise<Profile> {
    return call("profile_create", { name });
  }

  rename(id: string, name: string): Promise<Profile> {
    return call("profile_rename", { id, name });
  }

  delete(id: string): Promise<void> {
    return call("profile_delete", { id });
  }

  async getActive(): Promise<string | null> {
    const session = await call<{ activeProfile: string | null }>("session_get");
    return session.activeProfile;
  }

  setActive(id: string | null): Promise<void> {
    return call("session_set_active", { id });
  }
}
