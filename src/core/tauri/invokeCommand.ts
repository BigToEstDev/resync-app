import { invoke } from "@tauri-apps/api/core";

/**
 * The `kind` a command failed with (`src-tauri/src/error.rs`: `{ kind: "duplicateName" }`); `null` when the
 * failure is not a command's - a broken bridge, a missing command.
 */
export function commandErrorKind(error: unknown): string | null {
  if (typeof error === "object" && error !== null && "kind" in error) {
    const kind = (error as { kind: unknown }).kind;
    if (typeof kind === "string") return kind;
  }
  return null;
}

/**
 * Calls a typed command of the shell. On failure rejects with what `toFailure` makes of the error - the
 * failure type of the feature that called it.
 */
export async function invokeCommand<T>(
  command: string,
  args: Record<string, unknown> | undefined,
  toFailure: (error: unknown) => Error,
): Promise<T> {
  try {
    return await invoke<T>(command, args);
  } catch (error) {
    throw toFailure(error);
  }
}

/** The kind of a command error if it is one of `known`, "unexpected" otherwise. */
export function knownKind<K extends string>(error: unknown, known: readonly K[]): K | "unexpected" {
  const kind = commandErrorKind(error);
  return kind !== null && (known as readonly string[]).includes(kind) ? (kind as K) : "unexpected";
}
