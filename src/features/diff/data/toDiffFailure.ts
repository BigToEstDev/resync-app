import { knownKind } from "@/core/tauri/invokeCommand";

import { DIFF_FAILURE_KINDS, DiffFailure } from "../domain/DiffFailure";

/** A failed command of the diff or the sync as the failure of the feature; `path` - of the error, if any. */
export function toDiffFailure(error: unknown): DiffFailure {
  const path =
    typeof error === "object" && error !== null && "path" in error ? String(error.path) : null;
  return new DiffFailure(knownKind(error, DIFF_FAILURE_KINDS), path, error);
}
