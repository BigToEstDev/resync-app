import { invokeCommand, knownKind } from "@/core/tauri/invokeCommand";

import { FILTER_FAILURE_KINDS, FilterFailure } from "../domain/FilterFailure";

/** A command of the filters; fails with a `FilterFailure`. */
export function filterCommand<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  return invokeCommand<T>(
    command,
    args,
    (error) => new FilterFailure(knownKind(error, FILTER_FAILURE_KINDS), error),
  );
}
