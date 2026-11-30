import { listen } from "@tauri-apps/api/event";

import { invokeCommand } from "@/core/tauri/invokeCommand";

import type { SyncProgress, SyncReport } from "../domain/SyncReport";
import type { SyncRepository } from "../domain/SyncRepository";
import { toDiffFailure } from "./toDiffFailure";

/** The event of the progress of a sync (`src-tauri/src/commands/sync.rs`). */
const PROGRESS_EVENT = "sync-progress";

type ProgressPayload = SyncProgress & { profileId: string };

/** The sync through `sync_check` / `sync_run` / `sync_cancel` and the `sync-progress` event. */
export class TauriSyncRepository implements SyncRepository {
  check(profileId: string, run: number): Promise<number | null> {
    return invokeCommand<number | null>("sync_check", { id: profileId, run }, toDiffFailure);
  }

  async run(
    profileId: string,
    run: number,
    massDeletionConfirmed: boolean,
    onProgress: (progress: SyncProgress) => void,
  ): Promise<SyncReport> {
    // Listening before the sync starts: no progress of it is missed
    const unlisten = await listen<ProgressPayload>(PROGRESS_EVENT, ({ payload }) => {
      if (payload.profileId !== profileId) return;
      const { itemsDone, itemsTotal, bytesDone, bytesTotal } = payload;
      onProgress({ itemsDone, itemsTotal, bytesDone, bytesTotal });
    });
    try {
      return await invokeCommand<SyncReport>(
        "sync_run",
        { id: profileId, run, massDeletionConfirmed },
        toDiffFailure,
      );
    } finally {
      unlisten();
    }
  }

  cancel(profileId: string): Promise<void> {
    return invokeCommand<void>("sync_cancel", { id: profileId }, toDiffFailure);
  }
}
