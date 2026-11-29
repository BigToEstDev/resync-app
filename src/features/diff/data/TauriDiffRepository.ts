import { listen } from "@tauri-apps/api/event";

import { invokeCommand } from "@/core/tauri/invokeCommand";

import type { DiffNode, DiffReady, Resolved, Side, Toggled } from "../domain/DiffNode";
import type { DiffRepository } from "../domain/DiffRepository";
import { toDiffFailure } from "./toDiffFailure";

/** The event of the progress of a build (`src-tauri/src/commands/diff.rs`). */
const PROGRESS_EVENT = "diff-progress";

interface ProgressPayload {
  profileId: string;
  scanned: number;
}

function call<T>(command: string, args: Record<string, unknown>): Promise<T> {
  return invokeCommand<T>(command, args, toDiffFailure);
}

/**
 * The diff through `diff_build` / `diff_get` / `diff_children` / `diff_toggle` / `diff_resolve` /
 * `diff_filter_add` / `profile_baseline_forget` / `diff_cancel` and the `diff-progress` event.
 */
export class TauriDiffRepository implements DiffRepository {
  async build(profileId: string, onProgress: (scanned: number) => void): Promise<DiffReady> {
    // Listening before the build starts: no progress of it is missed
    const unlisten = await listen<ProgressPayload>(PROGRESS_EVENT, ({ payload }) => {
      if (payload.profileId === profileId) onProgress(payload.scanned);
    });
    try {
      return await call<DiffReady>("diff_build", { id: profileId });
    } finally {
      unlisten();
    }
  }

  current(profileId: string): Promise<DiffReady | null> {
    return call<DiffReady | null>("diff_get", { id: profileId });
  }

  children(profileId: string, nodeId: number, withUnchanged: boolean): Promise<DiffNode[]> {
    return call<DiffNode[]>("diff_children", { id: profileId, node: nodeId, withUnchanged });
  }

  toggle(profileId: string, run: number, nodeId: number): Promise<Toggled> {
    return call<Toggled>("diff_toggle", { id: profileId, run, node: nodeId });
  }

  resolve(profileId: string, run: number, nodeId: number, winner: Side | null): Promise<Resolved> {
    return call<Resolved>("diff_resolve", { id: profileId, run, node: nodeId, winner });
  }

  async addToFilter(profileId: string, run: number, nodeId: number): Promise<void> {
    // The profile it returns is read by the card on its own
    await call<unknown>("diff_filter_add", { id: profileId, run, node: nodeId });
  }

  forgetLastSync(profileId: string): Promise<void> {
    return call<void>("profile_baseline_forget", { id: profileId });
  }

  cancel(profileId: string): Promise<void> {
    return call<void>("diff_cancel", { id: profileId });
  }
}
