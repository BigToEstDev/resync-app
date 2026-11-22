import { listen } from "@tauri-apps/api/event";

import { invokeCommand, knownKind } from "@/core/tauri/invokeCommand";

import { DiffFailure, type DiffFailureKind } from "../domain/DiffFailure";
import type { DiffNode, DiffReady } from "../domain/DiffNode";
import type { DiffRepository } from "../domain/DiffRepository";

const KNOWN_KINDS: readonly DiffFailureKind[] = [
  "foldersNotChosen",
  "sourceMissing",
  "sourceNotFolder",
  "destinationNotFolder",
  "folderUnreadable",
  "samePath",
  "nestedPath",
  "notFound",
  "cancelled",
  "diffNotReady",
];

/** The event of the progress of a build (`src-tauri/src/commands/diff.rs`). */
const PROGRESS_EVENT = "diff-progress";

interface ProgressPayload {
  profileId: string;
  scanned: number;
}

function toFailure(error: unknown): DiffFailure {
  const path =
    typeof error === "object" && error !== null && "path" in error ? String(error.path) : null;
  return new DiffFailure(knownKind(error, KNOWN_KINDS), path, error);
}

function call<T>(command: string, args: Record<string, unknown>): Promise<T> {
  return invokeCommand<T>(command, args, toFailure);
}

/**
 * The diff through `diff_build` / `diff_get` / `diff_children` / `diff_cancel` and the `diff-progress`
 * event.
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

  cancel(profileId: string): Promise<void> {
    return call<void>("diff_cancel", { id: profileId });
  }
}
