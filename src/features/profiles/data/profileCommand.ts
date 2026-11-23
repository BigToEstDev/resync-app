import { invokeCommand, knownKind } from "@/core/tauri/invokeCommand";

import { KNOWN_FAILURE_KINDS, ProfileFailure } from "../domain/ProfileFailure";

/** A command of the profiles or the presets; fails with a `ProfileFailure`. */
export function profileCommand<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  return invokeCommand<T>(
    command,
    args,
    (error) => new ProfileFailure(knownKind(error, KNOWN_FAILURE_KINDS), error),
  );
}
