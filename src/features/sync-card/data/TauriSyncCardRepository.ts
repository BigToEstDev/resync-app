import { invokeCommand, knownKind } from "@/core/tauri/invokeCommand";

import { SyncCardFailure, type SyncCardFailureKind } from "../domain/SyncCardFailure";
import type { SyncCardRepository } from "../domain/SyncCardRepository";
import type { SyncPair } from "../domain/SyncPair";

const KNOWN_KINDS: readonly SyncCardFailureKind[] = [
  "samePath",
  "nestedPath",
  "versionsSamePath",
  "versionsNestedPath",
  "sourceFiltered",
  "destinationFiltered",
  "notFound",
];

/** The profile as the core sends it; the card needs only its pair. */
interface ProfileDto {
  sync: SyncPair;
}

function call<T>(command: string, args: Record<string, unknown>): Promise<T> {
  return invokeCommand<T>(
    command,
    args,
    (error) => new SyncCardFailure(knownKind(error, KNOWN_KINDS), error),
  );
}

/** The pair of a profile through `profile_get` / `profile_update_sync` - as the core has it, field for field. */
export class TauriSyncCardRepository implements SyncCardRepository {
  async get(profileId: string): Promise<SyncPair> {
    const profile = await call<ProfileDto>("profile_get", { id: profileId });
    return profile.sync;
  }

  async update(profileId: string, pair: SyncPair): Promise<SyncPair> {
    const profile = await call<ProfileDto>("profile_update_sync", { id: profileId, sync: pair });
    return profile.sync;
  }

  checkFilter(profileId: string): Promise<void> {
    return call<void>("profile_filter_check", { id: profileId });
  }
}
