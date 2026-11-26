/** Why loading or saving the card failed - the `kind` of the command error of the core. */
export type SyncCardFailureKind =
  | "samePath"
  | "nestedPath"
  | "versionsSamePath"
  | "versionsNestedPath"
  // The source or the destination is in the global filter
  | "sourceFiltered"
  | "destinationFiltered"
  | "notFound"
  | "unexpected";

/** `cause` - what the command or the bridge failed with, for the log. */
export class SyncCardFailure extends Error {
  constructor(
    readonly kind: SyncCardFailureKind,
    readonly cause?: unknown,
  ) {
    super(`sync card operation failed: ${kind}`);
    this.name = "SyncCardFailure";
  }
}

export function syncCardFailureKind(error: unknown): SyncCardFailureKind {
  return error instanceof SyncCardFailure ? error.kind : "unexpected";
}
