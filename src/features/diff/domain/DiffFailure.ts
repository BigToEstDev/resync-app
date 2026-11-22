/** Why building or reading a diff failed - the `kind` of the command error of the core. */
export type DiffFailureKind =
  | "foldersNotChosen"
  | "sourceMissing"
  | "sourceNotFolder"
  | "destinationNotFolder"
  | "folderUnreadable"
  | "samePath"
  | "nestedPath"
  | "notFound"
  | "cancelled"
  | "diffNotReady"
  | "unexpected";

/** `path` - the folder of `folderUnreadable`; `cause` - what the command or the bridge failed with, for the log. */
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
