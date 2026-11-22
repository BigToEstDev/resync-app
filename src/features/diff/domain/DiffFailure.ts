/** The kinds a command of the diff or the sync fails with - the `kind` of the command error of the core. */
export const DIFF_FAILURE_KINDS = [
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
  // The sync: another build or other folders, the profile is synced, the folders changed since the diff,
  // the destination could not be created
  "diffStale",
  "syncBusy",
  "diffOutdated",
  "destinationUnavailable",
] as const;

/** Why building, reading or syncing a diff failed; `unexpected` - not a failure of the core's. */
export type DiffFailureKind = (typeof DIFF_FAILURE_KINDS)[number] | "unexpected";

/** `path` - the folder of `folderUnreadable` / `destinationUnavailable`; `cause` - what the command or the bridge failed with, for the log. */
export class DiffFailure extends Error {
  constructor(
    readonly kind: DiffFailureKind,
    readonly path: string | null = null,
    readonly cause?: unknown,
  ) {
    super(`diff operation failed: ${kind}`);
    this.name = "DiffFailure";
  }
}

export function diffFailureOf(error: unknown): DiffFailure {
  return error instanceof DiffFailure ? error : new DiffFailure("unexpected", null, error);
}
