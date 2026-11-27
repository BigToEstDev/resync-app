/** Why a rule was not added to a filter or taken out - the `kind` of the command error of the core. */
export const FILTER_FAILURE_KINDS = [
  "filterMissing",
  "filterNotFolder",
  "filterNotFile",
  "filterDuplicate",
  "filterInsideAdded",
  "filterSourceNotChosen",
  "filterRoot",
  "filterOutside",
  "filterEmptyMask",
  "filterInvalidMask",
  "folderUnreadable",
  "syncBusy",
  "notFound",
] as const;

export type FilterFailureKind = (typeof FILTER_FAILURE_KINDS)[number] | "unexpected";

/** `cause` - what the command or the bridge failed with, for the log. */
export class FilterFailure extends Error {
  constructor(
    readonly kind: FilterFailureKind,
    readonly cause?: unknown,
  ) {
    super(`filter operation failed: ${kind}`);
    this.name = "FilterFailure";
  }
}

export function filterFailureKind(error: unknown): FilterFailureKind {
  return error instanceof FilterFailure ? error.kind : "unexpected";
}
