/** The kinds a command of the diff or the sync fails with - the `kind` of the command error of the core. */
export const DIFF_FAILURE_KINDS = [
  // The check before a scan or a sync: a folder of the profile not chosen, gone, not a folder
  "foldersNotChosen",
  "sourceMissing",
  "sourceNotFolder",
  "destinationMissing",
  "destinationNotFolder",
  "versionsNotChosen",
  "versionsMissing",
  "versionsNotFolder",
  "folderUnreadable",
  // A folder of the profile is in the global filter
  "sourceFiltered",
  "destinationFiltered",
  "samePath",
  "nestedPath",
  "versionsSamePath",
  "versionsNestedPath",
  "notFound",
  "cancelled",
  "diffNotReady",
  // The sync: another build or other folders, the profile is synced, the folders changed since the diff
  "diffStale",
  "syncBusy",
  "diffOutdated",
  // The sync deletes or replaces much of a side: it waits to be confirmed
  "massDeletion",
] as const;

/** Why building, reading or syncing a diff failed; `unexpected` - not a failure of the core's. */
export type DiffFailureKind = (typeof DIFF_FAILURE_KINDS)[number] | "unexpected";

/**
 * `path` - the folder of `folderUnreadable`; `cause` - what the command or the bridge failed with, for the log;
 * `count` - the files of `massDeletion`.
 */
export class DiffFailure extends Error {
  constructor(
    readonly kind: DiffFailureKind,
    readonly path: string | null = null,
    readonly cause?: unknown,
    readonly count: number | null = null,
  ) {
    super(`diff operation failed: ${kind}`);
    this.name = "DiffFailure";
  }
}

export function diffFailureOf(error: unknown): DiffFailure {
  return error instanceof DiffFailure ? error : new DiffFailure("unexpected", null, error);
}
