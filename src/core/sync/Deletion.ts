/** What the sync does with a file it would destroy - one it deletes or replaces (`resync-core` `sync::deletion`). */

/** Where the deleted and the replaced files of the destination go. */
export type DeletionMode = "permanent" | "trash" | "versioning";

export const DELETION_MODES: readonly DeletionMode[] = ["permanent", "trash", "versioning"];

/** How the files in a versions folder are named; the path from the root of the pair is kept. */
export type VersionNaming = "replace" | "timestampFile" | "timestampFolder";

export const VERSION_NAMINGS: readonly VersionNaming[] = [
  "replace",
  "timestampFile",
  "timestampFolder",
];

/** The core's defaults: to the trash, a folder for every sync. */
export const DEFAULT_DELETION_MODE: DeletionMode = "trash";
export const DEFAULT_VERSION_NAMING: VersionNaming = "timestampFolder";
