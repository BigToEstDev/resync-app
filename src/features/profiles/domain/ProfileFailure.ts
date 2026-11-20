/** Why an operation on profiles failed - the `kind` of the command error of the core. */
export type ProfileFailureKind =
  "emptyName" | "nameTooLong" | "duplicateName" | "limitReached" | "notFound" | "unexpected";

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
