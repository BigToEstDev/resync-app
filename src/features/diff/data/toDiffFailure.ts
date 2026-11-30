import { knownKind } from "@/core/tauri/invokeCommand";

import { DIFF_FAILURE_KINDS, DiffFailure } from "../domain/DiffFailure";

/**
 * A failed command of the diff or the sync as the failure of the feature; `path`, `count` - of the error,
 * if any.
 */
export function toDiffFailure(error: unknown): DiffFailure {
  const fields = typeof error === "object" && error !== null ? error : {};
  const path = "path" in fields ? String(fields.path) : null;
  const count = "count" in fields && typeof fields.count === "number" ? fields.count : null;
  return new DiffFailure(knownKind(error, DIFF_FAILURE_KINDS), path, error, count);
}
