import type { TFunction } from "i18next";

import type { DiffFailureKind } from "../../domain/DiffFailure";

/** The text of a failed build or sync for the user; `path` - the folder that could not be read. */
export function failureText(
  t: TFunction<["diff", "card", "common"]>,
  kind: DiffFailureKind,
  path: string | null,
): string {
  switch (kind) {
    case "foldersNotChosen":
      return t("error_folders_not_chosen");
    case "sourceMissing":
      return t("error_source_missing");
    case "sourceNotFolder":
      return t("error_source_not_folder");
    case "destinationMissing":
      return t("error_destination_missing");
    case "destinationNotFolder":
      return t("error_destination_not_folder");
    case "versionsNotChosen":
      return t("error_versions_not_chosen");
    case "versionsMissing":
      return t("error_versions_missing");
    case "versionsNotFolder":
      return t("error_versions_not_folder");
    case "folderUnreadable":
      return t("error_folder_unreadable", { path: path ?? "" });
    case "sourceFiltered":
    case "destinationFiltered":
      return t("card:error_filtered");
    case "samePath":
      return t("card:error_same_path");
    case "nestedPath":
      return t("card:error_nested_path");
    case "versionsSamePath":
      return t("card:error_versions_same_path");
    case "versionsNestedPath":
      return t("card:error_versions_nested_path");
    case "notFound":
      return t("card:error_not_found");
    case "diffStale":
    case "diffOutdated":
      return t("error_diff_stale");
    case "syncBusy":
      return t("error_sync_busy");
    // A mass deletion is asked about in its dialog, never shown as a failure
    case "cancelled":
    case "diffNotReady":
    case "massDeletion":
    case "unexpected":
      return t("common:error_unexpected");
  }
}
