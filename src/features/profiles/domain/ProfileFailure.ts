/**
 * Why an operation on profiles or presets failed - the `kind` of the command error of the core.
 * `syncBusy` - a profile is being synced; `lastPreset` - the only preset may not be deleted.
 */
export type ProfileFailureKind =
  | "emptyName"
  | "nameTooLong"
  | "duplicateName"
  | "limitReached"
  | "notFound"
  | "syncBusy"
  | "lastPreset"
  | "unexpected";

export const KNOWN_FAILURE_KINDS: readonly Exclude<ProfileFailureKind, "unexpected">[] = [
  "emptyName",
  "nameTooLong",
  "duplicateName",
  "limitReached",
  "notFound",
  "syncBusy",
  "lastPreset",
];

/** `cause` - what the command or the bridge failed with, for the log. */
export class ProfileFailure extends Error {
  constructor(
    readonly kind: ProfileFailureKind,
    readonly cause?: unknown,
  ) {
    super(`profile operation failed: ${kind}`);
    this.name = "ProfileFailure";
  }
}

/** The kind of any error: a `ProfileFailure` keeps its own, anything else is unexpected. */
export function failureKind(error: unknown): ProfileFailureKind {
  return error instanceof ProfileFailure ? error.kind : "unexpected";
}
