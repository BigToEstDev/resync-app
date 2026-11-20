import { invoke } from "@tauri-apps/api/core";

import type { Profile } from "../domain/Profile";
import { ProfileFailure, type ProfileFailureKind } from "../domain/ProfileFailure";
import type { ProfileRepository } from "../domain/ProfileRepository";

const KNOWN_KINDS: readonly ProfileFailureKind[] = [
  "emptyName",
  "nameTooLong",
  "duplicateName",
  "limitReached",
  "notFound",
  "unexpected",
];

// A command fails with `{ kind: "duplicateName" }` (`src-tauri/src/error.rs`); anything else - a broken
// bridge, a missing command - is unexpected
function toFailure(error: unknown): ProfileFailure {
  if (typeof error === "object" && error !== null && "kind" in error) {
    const kind = (error as { kind: unknown }).kind;
    if (KNOWN_KINDS.includes(kind as ProfileFailureKind)) {
      return new ProfileFailure(kind as ProfileFailureKind, error);
    }
  }
  return new ProfileFailure("unexpected", error);
}

async function call<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  try {
    return await invoke<T>(command, args);
  } catch (error) {
    throw toFailure(error);
  }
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
